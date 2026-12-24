// Checks that what the page writes can be read again.
import { readFileSync } from "node:fs";
import assert from "node:assert/strict";
import { decode, find, first } from "./answers.mjs";

const page = readFileSync(process.argv[2] ?? "target/playground/survey/index.html", "utf8");
const encode = new Function(page.split('<script id="codec">')[1].split("</script>")[0] + "; return encode")();
const items = JSON.parse(page.split('id="items">')[1].split("</script>")[0]);
for (const x of Object.values(items).flat()) assert.ok(x.ko && x.en, JSON.stringify(x));

const rater = "0123456789abcdef";
const words = { kind: "words", lang: "ko", rater, words: [20, 1, 2, 3, 4, 5, 6, 7, 20], phrases: [...items.phrases.keys()].reverse(), a: {} };
words.words.forEach((_, i) => [0, 1, 2, 3, 4, 5].forEach((d) => (words.a[`w${i}-${d}`] = (i + d) % 7)));
words.phrases.forEach((_, i) => (words.a[`p${i}`] = i % 11));
words.a["w0-1"] = null;
words.a.p3 = null;
const code = encode(words);
const read = decode(code);
assert.deepEqual(read.words[0], { word: items.words[20].ko, pleasure: -3, arousal: null, certainty: 2, care: 0, desire: 4, threat: 5 });
assert.equal(read.words.length, 8);
assert.equal(read.again.word, items.words[20].ko);
assert.deepEqual(read.phrases.slice(0, 4).map((p) => p.level), [0, 1, 2, null]);
assert.deepEqual(read.phrases[10], { phrase: items.phrases[2].ko, level: 10 });

const acts = { kind: "acts", lang: "en", rater, seen: [18, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 18], a: {} };
acts.seen.forEach((_, i) => (acts.a[i] = i === 1 ? { do: "skip" } : { do: "go", pick: i % 10 }));
const second = decode(encode(acts));
assert.deepEqual(second.answers.slice(0, 2), [{ situation: items.situations[18].id, choice: items.choices[0].id }, { situation: items.situations[1].id, choice: null }]);
assert.equal(second.again.choice, items.choices[2].id);

assert.equal(find(`### The code\n\n${code}\n\nthanks! ${encode(acts)}.`).length, 2);
for (const bad of ["", "_No response_", code.slice(0, -1), code.replace("ko", "xx"), code.replace("-2", "-9"), code + "0"]) assert.equal(find(bad).length, 0, bad);
const other = { ...read, rater: "f".repeat(16) };
assert.equal(first([{ sender: "a", answer: read }, { sender: "b", answer: read }, { sender: "a", answer: other }, { sender: "a", answer: second }]).length, 2);
console.log("every answer comes back as it was given");
