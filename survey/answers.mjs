// Reads the codes that the survey page makes.
//
//   node survey/answers.mjs collect        all answers sent as issues, one JSON object per line
//   node survey/answers.mjs read < codes   the same, from any text that contains codes
//   node survey/answers.mjs check          exit code 0 if $BODY contains a code
import { readFileSync } from "node:fs";
import { pathToFileURL } from "node:url";

const items = JSON.parse(readFileSync(new URL("items.json", import.meta.url), "utf8"));
const dimensions = ["pleasure", "arousal", "certainty", "care", "desire", "threat"];
const WORDS = 8, CASES = 12;
const shape = {
  1: new RegExp(`^(\\d\\d[0-6x]{6}){${WORDS + 1}}(\\d\\d[0-9ax]){${items.phrases.length}}$`),
  2: new RegExp(`^(\\d\\d[0-9x]){${CASES + 1}}$`),
};
const split = (text, size) => text.match(new RegExp(`.{${size}}`, "g"));
const place = (list, digits) => {
  const item = list[Number(digits)];
  if (!item) throw new Error(`there is no item ${digits}`);
  return item;
};
const distinct = (list) => {
  if (new Set(list).size !== list.length) throw new Error("something is answered twice");
};

/** Turns one code into answers. Throws if it is not a code that the page can make. */
export function decode(code) {
  const [, form, lang, rater, data] = /^muni([12])-(ko|en)-([0-9a-f]{16})-([0-9ax]+)$/.exec(code) ?? [];
  if (!form || !shape[form].test(data)) throw new Error("this is not a complete code");
  if (form === "1") {
    const end = (WORDS + 1) * 8;
    const words = split(data.slice(0, end), 8).map((w) => ({
      word: place(items.words, w.slice(0, 2))[lang],
      // Pleasure and care have a middle, so they go from -3 to 3. The others go from 0 to 6.
      ...Object.fromEntries(dimensions.map((d, i) => [d, w[2 + i] === "x" ? null : Number(w[2 + i]) - (d === "pleasure" || d === "care" ? 3 : 0)])),
    }));
    const phrases = split(data.slice(end), 3).map((p) => ({ phrase: place(items.phrases, p.slice(0, 2))[lang], level: p[2] === "x" ? null : parseInt(p[2], 16) }));
    const again = words.pop();
    distinct(words.map((w) => w.word));
    distinct(phrases.map((p) => p.phrase));
    if (again.word !== words[0].word) throw new Error("the last word is not the first one");
    return { form: 1, rater, lang, words, again, phrases };
  }
  const answers = split(data, 3).map((a) => ({ situation: place(items.situations, a.slice(0, 2)).id, choice: a[2] === "x" ? null : place(items.choices, a[2]).id }));
  const again = answers.pop();
  distinct(answers.map((a) => a.situation));
  if (again.situation !== answers[0].situation) throw new Error("the last situation is not the first one");
  return { form: 2, rater, lang, answers, again };
}

/** Finds the valid codes in a text. */
export function find(text) {
  return (text?.match(/\bmuni[12]-(?:ko|en)-[0-9a-f]{16}-[0-9ax]+\b/g) ?? []).flatMap((code) => {
    try {
      return [decode(code)];
    } catch {
      return [];
    }
  });
}

/** Keeps the first answer that each sender gave to each survey. */
export function first(sent) {
  const seen = new Set();
  return sent.filter(({ sender, answer }) => {
    const keys = [`${answer.form} ${answer.rater}`, ...(sender ? [`${answer.form} from ${sender}`] : [])];
    const known = keys.some((k) => seen.has(k));
    keys.forEach((k) => seen.add(k));
    return !known;
  }).map(({ answer }) => answer);
}

async function issues() {
  const sent = [];
  for (let page = 1; ; page++) {
    const url = `https://api.github.com/repos/muniworld/muni/issues?labels=survey&state=all&direction=asc&per_page=100&page=${page}`;
    const token = process.env.GH_TOKEN;
    const reply = await fetch(url, { headers: token ? { authorization: `Bearer ${token}` } : {} });
    if (!reply.ok) throw new Error(`GitHub answered ${reply.status}`);
    const list = await reply.json();
    for (const issue of list) if (!issue.pull_request) for (const answer of find(issue.body)) sent.push({ sender: issue.user?.login, answer });
    if (list.length < 100) return sent;
  }
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const command = process.argv[2];
  if (command === "check") process.exit(find(process.env.BODY).length ? 0 : 1);
  if (command !== "collect" && command !== "read") {
    console.error("node survey/answers.mjs collect | read | check");
    process.exit(2);
  }
  const sent = command === "collect" ? await issues() : find(readFileSync(0, "utf8")).map((answer) => ({ answer }));
  // No user names are written.
  const kept = first(sent);
  for (const answer of kept) console.log(JSON.stringify(answer));
  const count = (form) => kept.filter((a) => a.form === form).length;
  console.error(`words: ${count(1)}, situations: ${count(2)}, repeated and left out: ${sent.length - kept.length}`);
}
