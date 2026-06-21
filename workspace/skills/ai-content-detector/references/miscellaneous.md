# Miscellaneous AI Patterns

## Sudden shift in writing style
A sudden shift in an editor's writing style—such as unexpectedly flawless grammar compared to their prior communication, or suddenly switching English varieties (e.g., from Indian English to American English)—may indicate AI tool usage. LLMs default to American English.

## Overwhelmingly verbose edit summaries
AI-generated edit summaries are often unusually long, written as formal, first-person paragraphs without abbreviations, and they conspicuously itemize Wikipedia's conventions.
*Example:* `I formalized the tone, clarified technical content, ensured neutrality, and indicated citation needs...`

## "Submission statements" in AFC drafts
At least one LLM tends to insert hidden HTML comments (`<!-- -->`) containing "submission statements" intended for reviewers, explicitly explaining why the draft meets Wikipedia guidelines (WP:RS, WP:NBIO). This immediately gives away that the draft is LLM-generated.

## Pre-placed maintenance templates
LLMs occasionally generate drafts that include an AfC review template already set to "declined" (`{{AfC submission|d}}`), devoid of reviewer feedback. The creator then asks on a help desk why it was declined. They may also confidently add incorrect maintenance tags or protection templates (e.g., `{{Use mdy dates|date=February 2025}}` randomly placed in a sandbox).

---

# Historical Indicators (Older Models 2022-2024)
*These indicators are rare in modern LLMs but useful for finding older undetected AI edits.*

## Didactic disclaimers
Older LLMs added disclaimers like `it's important/critical/crucial to note/remember/consider` to warn users about safety, controversy, or variations in jurisdictions.

## Section summaries
When generating longer outputs, older LLMs often added a "Conclusion" section or ended every section with a summary like `In summary,`, `In conclusion,`, or `Overall,`.

## Prompt refusal
`As an AI language model, I cannot...` or `I'm sorry, but I can't...`. Outright refusals pasted into articles have become increasingly rare.

## Abrupt cut offs
Older AI tools (like early ChatGPT) would abruptly stop generating content mid-sentence if they hit a token limit, requiring the user to click "continue generating." Users would sometimes paste the abruptly cut-off text as-is.