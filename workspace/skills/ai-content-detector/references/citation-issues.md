# AI Citation Issues

## Broken external links
If a new article or draft has multiple citations with external links, and several of them return 404 errors (and are not found in the Internet Archive), it strongly indicates the links were hallucinated by AI and never existed.

## Invalid DOI and ISBNs
Unresolvable DOIs and invalid ISBN checksums are very likely signs of hallucinated references.

## Outdated access-dates
Citations may include an `access-date` that looks unexpectedly old relative to when the edit was made (e.g., editing in late 2025 but the date says "2023"). If a large number of citations share the exact same old `access-date`, it points to AI-assisted text (though it could also be copied citations).

## DOIs that lead to unrelated articles
An LLM may generate a seemingly valid DOI that actually points to a completely unrelated scholarly article. Furthermore, the journal volume/issue numbers often will not match the publication date or the author.

## Book citations without page numbers or URLs
LLMs often generate book citations that omit page numbers. The book may exist and the topic may broadly match, but without a page number, it is impossible to verify the specific claims. Even if a page number is given, searching an online version of the text often reveals the cited information is entirely absent.

## Incorrect or unconventional use of references
AI tools may attempt to use Wikipedia citation syntax but fail:
- Repeatedly placing the full `<ref>{{cite...}}</ref>` text after every single sentence instead of using named references.
- Using weird symbols like `↩` to indicate footnotes (e.g., `1. KLAS Research. (2024). ↩`).

## UTM Trackers (utm_source=)
Chatbots often inject their own UTM tracking parameters into URLs they browse or generate.
- `utm_source=chatgpt.com` or `utm_source=openai` (ChatGPT)
- `utm_source=copilot.com` (Microsoft Copilot)
- `referrer=grok.com` (Grok)
*(Note: This proves an AI was used to find the link, but not necessarily that it wrote the text.)*

## Named references declared but unused
LLMs often generate `<references>` blocks containing `<ref name="xyz">URL</ref>` tags, but then fail to actually use `<ref name="xyz" />` in the article body. This results in glaring red cite errors at the bottom of the page (`Cite error: A list-defined reference named "xyz" is not used in the content`).