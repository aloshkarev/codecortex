# AI Markup & Bugs

## Use of Markdown
Chatbots default to using Markdown, while Wikipedia uses wikitext.
- Asterisks (`*`) or underscores (`_`) for bold/italic instead of single-quotes (`'`).
- Hash symbols (`#`) instead of equals signs (`=`) for section headings.
- Parentheses `()` instead of square brackets `[]` around URLs.
- Three backticks ` ```wikitext ` for fenced code blocks pasted straight into the text.

*(Note: Markdown alone is not definitive proof, as developers and apps often use it, but mixing Markdown with faulty wikitext strongly indicates AI generation.)*

## Broken wikitext
Chatbots are not proficient in wikitext and often produce garbled syntax, such as malformed category links containing Markdown parser errors, date strings, or errors inside the brackets.

## turn0search0
ChatGPT may include placeholders surrounded by Private Use Area Unicode points where it links to an external site.
- `citeturn0search0` or `0`
- Images rendering as `iturn0image0`
- Other variants: `turn0news0`, `turn1file0`

## Reference markup bugs: contentReference, oaicite, +1, attached_file, grok_card
AI bots may add glitchy code in place of reference links:
- `:contentReference[oaicite:0]{index=0}` (ChatGPT)
- `[oai_citation:0‡domain.com]`
- `Wikipedia+1`, `Ignyte+3`
- `[attached_file:1]`, `[web:1]` (Perplexity)
- `<grok-card data-id="..." data-type="citation_card">` (Grok)

## attribution and attributableIndex
ChatGPT may add JSON-formatted code at the ends of sentences:
- `({"attribution":{"attributableIndex":"X-Y"}})`

## Non-existent or out-of-place categories
LLMs hallucinate non-existent categories (red links) that sound like plausible SEO keywords, or they use obsolete/renamed categories.

## Non-existent templates
LLMs hallucinate non-existent templates (especially plausible-sounding infoboxes like `{{Infobox ancient population}}` instead of `{{Infobox archaeological culture}}`) and hallucinate non-existent template parameters.