# AI Language & Grammar Patterns

## High density of "AI vocabulary" words

LLMs overuse specific words. The distribution changes over time, so you can roughly date the text based on the vocabulary used. One or two words might be coincidental, but an edit introducing many of them is a strong tell.

**Words to watch by Era:**
- **2023 to mid-2024 (GPT-4):** `Additionally`, `boasts` (meaning "has"), `bolstered`, `crucial`, `delve`, `emphasizing`, `enduring`, `garner`, `intricate/intricacies`, `interplay`, `key` (as an adjective), `landscape` (as an abstract noun), `meticulous/meticulously`, `pivotal`, `underscore` (as a verb), `tapestry` (as an abstract noun), `testament`, `valuable`, `vibrant`
- **Mid-2024 to mid-2025 (GPT-4o):** `align with`, `bolstered`, `crucial`, `emphasizing`, `enhance`, `enduring`, `fostering`, `highlighting`, `pivotal`, `showcasing`, `underscore`, `vibrant`
- **Mid-2025 and on (GPT-5):** `emphasizing`, `enhance`, `highlighting`, `showcasing` (plus media coverage buzzwords).

*Note: The word "delve" dropped off sharply in 2025.*

## Avoidance of basic copulatives ("is"/"are" phrases)

LLM-generated text often substitutes simpler copulas (`is`, `are`, `has`) with elaborate verbs. This is especially visible in AI copyedits, which often "improve" simple text in this way.

**Words to watch:**
`serves as/stands as/marks/represents [a]`, `boasts/features/offers [a]`, `ventured into politics as a candidate` (instead of `was a candidate`).

*Note: Does not apply to Wikipedia leads ("Subject is a..."), as LLMs emulate these perfectly.*

## Negative parallelisms

LLMs frequently use parallel constructions involving "not", "but", or "however" to sound balanced, thoughtful, or to challenge an imagined incomplete conclusion.

- **Not just X, but also Y:** "Not only a work of self-representation, but a visual document..."
- **Not X, but Y:** "It is not a mirror but a portal: not a representation of self, but a mechanism..."

## Rule of three

LLMs overuse the 'rule of three' to make superficial analyses appear comprehensive:
- "adjective, adjective, adjective"
- "short phrase, short phrase, and short phrase"

## Elegant variation

Generative AI has a repetition-penalty code meant to discourage reusing words too often. When an LLM mentions a main subject, it will repeatedly use different synonyms or related terms (e.g., "protagonist," "key player," "eponymous character") when mentioning it again, rather than simply repeating the name or using pronouns naturally.

## False ranges

LLMs employ "figurative" (or meaningless) "from ... to ..." constructions that purport to signify a scale, but the endpoints are loosely related or unrelated, and no meaningful scale can be inferred.

*Example:* "...from the birth and death of stars that forge the elements of life, to the enigmatic dance of dark matter and dark energy that shape its destiny."