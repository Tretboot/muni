# Security

Muni is a research prototype. Nobody should rely on it to keep people safe yet, so most problems can be reported in the open.

**A false proof** is the most serious bug that Muni can have: a program is accepted, the world behaves as declared, and an invariant still breaks. Please open a [bug report](https://github.com/muniworld/muni/issues/new?template=bug.yml) with the program. We treat it before anything else.

**A vulnerability** that could harm someone who runs `muni` or opens a file, such as a program that escapes from the playground, should not be described in public first. Use **Report a vulnerability** in the [Security tab](https://github.com/muniworld/muni/security). If that button is missing, open an issue that only says that you would like a private channel, without details.

[Guarantees and limits](spec/guarantees.md) says what a proof covers and what it does not.
