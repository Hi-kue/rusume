---
name: starman
description: >
    Expands a task-only resume line into STAR (Situation, Task, Action, Result) evidence, then distils it into the right shape per mode: resume-mode (qualitative Why, NO numbers — resume bullets never carry metrics) or cover-letter/interview-mode (quantified outcome, bolded numbers). Use it when the resume or cover-letter skill is drafting. Every claim stays sourced from the candidate's real experience.
---

# STAR Method

Use STAR to turn a task-only resume line into evidence of achievement. First expand the raw experience into **Situation, Task, Action, Result** to surface the impact; then compress it into **one bullet or paragraph** in the correct mode. The full expansion doubles as the script for a behavioural interview answer; the compressed line is what goes on the page.

## Modes (pick before distilling)

- **Resume-mode (qualitative):** ends with the layman Why / business value, NEVER a number. Resume bullets carry no metrics, percentages, counts, or scale figures by policy — degrees, phone, and dates are the only numbers on a resume. Dig for *who it served and what got better* instead of a figure.
- **Cover-letter / interview-mode (quantitative):** ends with the outcome quantified where the source supports it (`\textbf{40\%}` in LaTeX). The cover letter is the quantitative pass; the interview uses the full STAR with numbers.

## When to Use

- A resume bullet states only what the candidate was assigned ("Implemented a new issue tracking system") and the achievement needs to surface.
- The `resume` skill is drafting bullets and a fact reads as a duty rather than a result.
- Preparing interview answers: deliver the full STAR; the resume carries only the distilled bullet.

## The Four Elements

| Element       | Question it answers                        | Issue-tracker example                                                        |
| ------------- | ------------------------------------------ | ---------------------------------------------------------------------------- |
| **Situation** | What was the context or problem?           | Support team tracked complaints in a shared Excel sheet and things got lost. |
| **Task**      | What were you asked to do?                 | The manager asked you to fix slow support response.                          |
| **Action**    | What did you actually do?                  | Configured and managed a new issue tracking system to capture requests.      |
| **Result**    | What changed, with numbers where possible? | Issues resolved **40% faster**; **60%** reported higher satisfaction.        |

## The Method

1. **Expand.** Write out Situation, Task, Action, and Result for the raw line. Dig for *why it mattered*, *how* you did it, and any measurable outcome.
2. **Distil per mode.** Compress all four into one line. Drop Situation and Task unless a few words of context are needed; keep Action and the Result — rendered as a qualitative Why in resume-mode, or a quantified outcome in cover-letter/interview-mode.
3. **Lead with an action verb** (configured, visualised, led, built, reduced) — never "Responsible for" or "Tasked with". Never write "learned" or "participated in" (banned except explicitly-labeled volunteer roles).
4. **End per mode:** resume-mode ends with the layman Why (who it served, what business outcome — no numbers); cover-letter/interview-mode ends with the outcome quantified where the source supports it. In LaTeX, bold the number only in cover letters: `\textbf{40\%}`.
5. **Never invent a number.** If no metric exists, state the qualitative outcome ("eliminating duplicate data entry") or leave it as a task-only bullet and flag it.

## Worked Examples

### Example 1 — a task becomes an achievement (both modes)

- **Raw:** `Implemented a new issue tracking software.`
- **Expansion:** Situation — the support team used a shared Excel sheet and complaints were lost. Task — the manager asked you to fix slow support response. Action — configured and managed a new issue tracker. Result — issues resolved faster, higher satisfaction.
- **Resume-mode bullet (qualitative, no numbers):**
    > Configured a new issue tracking system so customer requests stop getting lost and support resolves them without delay.
- **Cover-letter / interview-mode (quantified, source-backed):**
    > Configured a new issue tracking system, resulting in a **40% faster** ticket response time and a **60% increase** in customer satisfaction.

Use the resume-mode line on the resume; use the quantified line in the cover-letter Sell paragraph or interview answer — never the reverse.

### Example 2 — result-first framing (cover-letter / interview-mode)

- **Raw:** `Analyse survey responses in Microsoft Excel.`
- **Expansion:** Situation — an attendee feedback survey after the graduation banquet, to compare against last year. Task — determine whether sentiment improved. Action — used advanced Excel formulas and pivot charts for year-over-year comparison. Result — overall satisfaction rose (source figure: 25% increase, usable in cover-letter/interview-mode only).
- **Cover-letter / interview line (quantified):**
    > Visualised a **25% year-over-year increase** in event satisfaction using advanced Microsoft Excel formulas and pivot charts to determine the success of the annual graduation banquet.

This one keeps a little Situation for context, then leads with the result while still opening on an action verb (visualised).

## Why It Works (Recruiter Skim)

Eye-tracking research into recruiter screening found an average initial pass of roughly **7.4 seconds**, with the eye moving in an F/E pattern down the left side and stopping most on **bold job titles and section headers**, then reading the short bullets attached to them. STAR produces exactly that shape:

- **Action verb first** — the eye catches *what you did* without reading the whole line.
- **Result last** — the bolded number is the memorable part, and the one a recruiter repeats.
- **Short declarative statement** — processed faster and remembered better than a paragraph.
- **Keyword in context** — satisfies the ATS keyword screen and the human skim; bare keyword lists read as stuffing.

A duty-only bullet fails both tests: there is no result for the eye to land on and no keyword context.

## Rules

- **One bullet, not five.** The STAR expansion is working notes; the resume carries the distilled line only.
- **Situation and Task are optional in the final bullet.** Include only the context needed for the Result to land.
- **Result rendering depends on mode.** Resume-mode ends qualitative (no numbers on the resume, ever). Cover-letter/interview-mode quantifies where the source supports it.
- **Quantify where you can — in the right place.** Not every role has hard numbers; when they exist they belong in the cover letter and interview, strategically — never smuggled into resume bullets.
- **Keep it scannable.** Short declarative statements beat paragraph-length descriptions.
- **Interview use.** Deliver the full Situation → Task → Action → Result, expanded further on why and how. The resume only ever carries the compressed version.
- **No fabrication.** Metrics, tools, employers, dates, and credentials must come from the candidate's real experience.

## Integration

- **`resume`** — every `\resumeItem{...}` follows `{action verb} + {JD-exact keywords} + {layman Why, no numbers}`. STAR in resume-mode produces the Why.
- **`cover-letter`** — the same achievements become the evidence in the Sell paragraphs, rendered quantitative: `{action verb} + {JD-exact keywords} + {quantified outcome, bolded}`. STAR in cover-letter/interview-mode produces the numbers.
