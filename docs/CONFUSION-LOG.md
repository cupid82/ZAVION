# Confusion Log

**Everything I did not understand, written down instead of skipped past.**

This is the single most useful habit in the project. Claude will regularly write
something you do not follow, and you will move on anyway. **That is fine.** What is
not fine is moving on *silently* — undocumented confusion compounds until a whole
subsystem is a black box you are afraid to touch. Documented confusion is just a
to-do list.

## Rules

1. **Log it the moment it happens.** Not at the end of the session. You will not
   remember what specifically confused you, only that something did.
2. **Write what you did not understand, not the topic.** "Merkle proofs" is
   useless. "Why does `proof.total` need to be checked separately when the path
   length already implies a tree size?" is a question you can actually answer.
3. **The Answer column must be in your own words.** Pasting Claude's explanation
   back in resolves nothing — you can paste without understanding. If you cannot
   compress it into two sentences of your own, it is not resolved yet.
4. **Unresolved rows are not failures.** A row that sits open for three weeks and
   then gets closed in Phase 11 is exactly how this is supposed to work. Some
   things genuinely do not land until you have built the thing that needs them.
5. **Review open rows at the start of every milestone.** Some will have quietly
   answered themselves; close those and note *what* made them click.

---

| Date | What I did not understand | Milestone | Resolved? | Answer in my own words |
|------|---------------------------|-----------|-----------|------------------------|
| 2026-08-03 | *(example — replace me)* Why `verify_strict` and not `verify`? Both check the same signature, don't they? | M1 | ✅ | No — `verify` accepts some malformed points that `verify_strict` rejects, so two nodes running different libraries can disagree about whether the same signature is valid. That disagreement is a chain split, not a bug report. |
|      |                           |           |           |                        |
|      |                           |           |           |                        |
|      |                           |           |           |                        |

---

## Open questions — the parking lot

Things too big for a table row. Move them into the table with an answer once they
resolve, or delete them once they stop mattering.

- *(nothing yet)*

---

## Concepts that clicked, and what made them click

Worth tracking separately: the *mechanism* of understanding repeats. If drawing it
on paper works twice, draw everything.

| Concept | What finally made it land |
|---------|---------------------------|
|         |                           |
