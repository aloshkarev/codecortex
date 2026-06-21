# AI Content Patterns

Large Language Models (LLMs) use statistical algorithms to infer what should come next based on large training corpora. This leads to a regression to the mean: specific, nuanced facts are smoothed over into generic, positive descriptions that could apply to many topics. 

## Undue emphasis on significance, legacy, and broader trends

LLM writing often puffs up the importance of the subject matter by adding statements about how arbitrary aspects of the topic represent or contribute to a broader topic.

**Words to watch:**
`stands/serves as`, `is a testament/reminder`, `a vital/significant/crucial/pivotal/key role/moment`, `underscores/highlights its importance/significance`, `reflects broader`, `symbolizing its ongoing/enduring/lasting`, `contributing to the`, `setting the stage for`, `marking/shaping the`, `represents/marks a shift`, `key turning point`, `evolving landscape`, `focal point`, `indelible mark`, `deeply rooted`

**Common Traits:**
- Statements added even for mundane subjects (e.g., etymology or population data).
- For biology topics, over-emphasis on connections to the broader ecosystem or conservation efforts, even if none exist.
- Hedging preambles acknowledging a subject is low-profile before discussing its importance anyway.

## Undue emphasis on notability, attribution, and media coverage

LLMs act as if the best way to prove notability is to bludgeon readers with claims of notability and media coverage.

**Words to watch:**
`independent coverage`, `local/regional/national/[country name] media outlets`, `music/business/tech outlets`, `profiled in`, `written by a leading expert`, `active social media presence`

**Common Traits:**
- Emphasizing sources in the body text for trivial coverage or uncontroversial facts (where a human would just use an inline citation).
- Inaccurately attributing their own superficial analyses to the source.
- Claiming entities "maintain an active social media presence" (common in text from 2024 onwards).
- Creating entire sections just to list media coverage instead of summarizing the content as pros.

## Superficial analyses

AI chatbots tend to insert superficial analysis of information, often relating to significance, recognition, or impact.

**Words to watch:**
`highlighting/underscoring/emphasizing ...`, `ensuring ...`, `reflecting/symbolizing ...`, `contributing to ...`, `cultivating/fostering ...` (in the figurative sense), `encompassing ...`, `valuable insights`, `align/resonate with`

**Common Traits:**
- Attaching present participle ("-ing") phrases at the ends of sentences.
- Synthesizing claims or stating unattributed opinions.
- Attaching statements to named sources regardless of what the sources actually say (common in RAG-based systems).

## Promotional and advertisement-like language (Puffery)

LLMs struggle to maintain a neutral tone, often skewing toward promotional language, even when instructed to use an encyclopedic tone.

**Words to watch:**
`boasts a`, `vibrant`, `rich` (in the figurative sense), `profound`, `enhancing`, `showcasing`, `exemplifies`, `commitment to`, `natural beauty`, `nestled`, `in the heart of`, `groundbreaking` (in the figurative sense), `renowned`, `featuring`, `diverse array`

**Common Traits:**
- When describing "cultural heritage" or geography, constantly reminding the reader of its importance.
- Adopting a press-release or commercial-esque tone for people or companies.
- Using blatantly positive text (especially in older LLMs like GPT-4).

## Vague attributions and overgeneralization of opinions (Weasel Words)

AI chatbots tend to attribute opinions or claims to vague authorities and exaggerate the quantity of sources.

**Words to watch:**
`Industry reports`, `Observers have cited`, `Experts argue`, `Some critics argue`, `several sources/publications` (when only few sources are cited), `such as` (before exhaustive word lists)

**Common Traits:**
- Presenting views from one or two sources as widely held.
- Mentioning "reviewers" or "scholars" while only citing one person.
- Implying lists of examples are non-exhaustive when no other examples exist.

## Outline-like conclusions about challenges and future prospects

LLM-generated articles often include rigid formulaic structures for conclusions.

**Words to watch:**
`Despite its... faces several challenges...`, `Despite these challenges`, `Challenges and Legacy`, `Future Outlook`

**Common Traits:**
- A "Challenges" section that begins with "Despite its [positive words], [subject] faces challenges..."
- Concluding with a vaguely positive assessment or speculation about potential initiatives.
- Highly rigid outline structure.

## Leads treating broad article titles as proper nouns
In AI-generated articles about topics without a proper name (like list articles), the lead may introduce and define the article's title as a standalone real-world entity.
Example: *The "List of songs about Mexico" is a curated compilation...*

## Vague "See also" sections
LLMs tend to fill "See also" sections with extremely broad terms (e.g., linking a startup to the general "Financial technology" article) or non-existent articles.