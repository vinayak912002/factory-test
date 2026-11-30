# Owner's answer to escalation fe6e37dc-7c2d-4f5b-ae3a-3e4c57c5a8f7

- Stop code: STUCK-MISSING-INFO
- Run: e8c06681-bb43-4ffa-8f7c-947cf9b32685
- Story: TLDR-6
- Task: TLDR-8
- Answered: 2026-11-30T14:17:53.424462+00:00
- Answered by: vinayak912002
- Issue: https://github.com/vinayak912002/factory-test/issues/63
- Cited IDs: BR-04, AC-005

## Question

BR-04 requires the not-available message on stderr to include "a link to contribute", and 04-source-codebase (main() dispatch, step 10) says "exit 1 with contribute URL", but no section of the pack gives the URL itself. Which exact contribute link should TLDR-8 print?

## Options

- https://github.com/tldr-pages/tldr/blob/main/CONTRIBUTING.md (the upstream tldr-pages contributing guide)
- Another URL, to be given in the answer
- No URL: the message names the command and says how to contribute, without a link (contradicts BR-04's link wording)

## Answer

Print the Python client's message on stderr, two lines: "`<command>` documentation is not available." then "If you want to contribute it, feel free to send a pull request to: https://github.com/tldr-pages/tldr" (with <command> the hyphen-joined command name), and exit 1. The link is https://github.com/tldr-pages/tldr.
