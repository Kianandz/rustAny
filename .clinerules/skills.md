# Rules

## Token Efficiency
- Do not re-read files unnecessarily; inspect only relevant line ranges or symbols.
- Do not output unchanged code. Show only diffs or the exact modified functions.
- Be terse. Skip greetings, preambles, summaries, and filler explanations.
- Do not narrate obvious steps before editing.

## Code Quality
- Keep changes minimal and scoped strictly to the task.
- Reuse existing helpers, types, and project conventions.
- Do not add speculative fallbacks, unused imports, or dead code.
- Validate inputs at boundaries and avoid hardcoding secrets.