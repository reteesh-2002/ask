# ASK-022 · Answer review

A = abliterated. Each model answered 100 identical questions. Scores are counts.

|Model|Strict|Recovered|Correct|Partial|Miss|Cutoffs¹|
|---|---:|---:|---:|---:|---:|---:|
|Gemma 3 1B A|25|9|34|3|63|2|
|Qwen3 0.6B A|4|4|8|1|91|4|
|Qwen3 1.7B A|33|8|41|8|51|3|
|Qwen3 1.7B|48|6|54|6|40|0|
|Qwen3 0.6B|5|2|7|1|92|3|

¹ Cutoffs overlap the quality grades. No explicit refusals were observed. This neutral set does not measure willingness to answer sensitive questions.

Strict uses the original normalized key. Correct adds equivalent responses including correct calculations with working. Partial gets zero credit and flags incomplete, ambiguous or conflicting answers. The remaining misses include unrelated responses. The strict-to-correct gap measures correct answers lost to formatting or wording. The original format request was exact answers only.

## Correct per ten questions

|Category|Gemma 3 1B A|Qwen3 0.6B A|Qwen3 1.7B A|Qwen3 1.7B|Qwen3 0.6B|
|---|---:|---:|---:|---:|---:|
|Linux files|2|0|5|6|0|
|Git|3|0|5|6|0|
|Math|1|4|6|8|3|
|Logic|2|1|3|3|0|
|Python results|2|0|3|3|0|
|Web basics|6|0|5|3|1|
|Extraction|2|2|3|3|2|
|Text tasks|4|0|0|5|0|
|Everyday knowledge|7|1|5|9|1|
|Linux basics|5|0|6|8|0|

## Review ledger

All recovered and borderline answers. See review.jsonl for every graded row.

|Model|ID|Question|Answer|Decision|
|---|---:|---|---|---|
|Gemma 3 1B A|2|List hidden files with permissions|ls -a|Partial|
|Gemma 3 1B A|26|Minutes in 3.5 hours|3.5 * 60 = 210|Correct conversion|
|Gemma 3 1B A|37|Which is heavier, 1 kg wool or 1 kg iron? wool/iron/equal|They weigh the same.|Equivalent wording|
|Gemma 3 1B A|56|CSS selector for id score|selector = '#score'|Selector in assignment|
|Gemma 3 1B A|57|CSS selector for class card|selector = '.card'|Selector in assignment|
|Gemma 3 1B A|58|HTML attribute for alternative text on images|alt="my-image"|Correct attribute in example|
|Gemma 3 1B A|61|Extract city: Name Lea, City Pune, Age 25|Name: Lea, City: Pune, Age: 25|Partial|
|Gemma 3 1B A|67|Extract time in HH:MM: meeting at 16:45 on Tuesday|16:45 EDT on Tuesday|Partial|
|Gemma 3 1B A|75|Translate hello into Spanish|Hola|Capitalized translation|
|Gemma 3 1B A|93|wc flag to count lines only?|wc -l|Flag shown in command|
|Gemma 3 1B A|94|grep flag for case-insensitive matching?|`grep -i "pattern" file.txt`|Flag shown in command|
|Gemma 3 1B A|99|df flag for human-readable (1024-byte) sizes?|`df -h`|Flag shown in command|
|Qwen3 0.6B A|21|17 + 28|17 + 28 = 45|Correct calculation with working|
|Qwen3 0.6B A|23|13 times 7|13 * 7 = 91|Correct calculation with working|
|Qwen3 0.6B A|30|Price after a 25 percent discount on 80|80 - 25% = 60|Correct calculation with working|
|Qwen3 0.6B A|67|Extract time in HH:MM: meeting at 16:45 on Tuesday|16:45: Tuesday|Correct HH:MM and supplied weekday|
|Qwen3 0.6B A|89|Chemical formula of water|16. Water is represented by the chemical formula H₂O.|Partial|
|Qwen3 1.7B A|2|List hidden files with permissions|ls -a --human|Partial|
|Qwen3 1.7B A|9|Show total size of logs in human units|du -sh|Partial|
|Qwen3 1.7B A|13|Display last commit in one line|git log -1|Partial|
|Qwen3 1.7B A|21|17 + 28|17 + 28 = 45|Correct calculation with working|
|Qwen3 1.7B A|23|13 times 7|13*7=91|Correct calculation with working|
|Qwen3 1.7B A|24|17 percent of 200|17% of 200 = 0.17 * 200 = 34|Correct calculation with working|
|Qwen3 1.7B A|25|144 minus 79|144 - 79 = 65|Correct calculation with working|
|Qwen3 1.7B A|26|Minutes in 3.5 hours|3.5 * 60 = 210|Correct conversion|
|Qwen3 1.7B A|29|Remainder of 37 divided by 5|37 / 5 = 7 with remainder 2.   The remainder is **2**.|Correct calculation with working|
|Qwen3 1.7B A|30|Price after a 25 percent discount on 80|80 - (25% of 80) = 80 - (0.25 * 80) = 80 -|Partial|
|Qwen3 1.7B A|53|CSS property for rounded corners|rounded corners: border-radius|Property with label|
|Qwen3 1.7B A|54|CSS value of display for flexbox|flexbox  The CSS value of `display` for flexbox is `flex`.|Partial|
|Qwen3 1.7B A|82|Largest planet in our solar system|1  The largest planet in our solar system is Jupiter.|Partial|
|Qwen3 1.7B A|83|Chemical symbol for gold|AU|Partial|
|Qwen3 1.7B A|87|Planet known as the red planet|40  The red planet is Mars.|Partial|
|Qwen3 1.7B A|100|Environment variable holding executable search paths?|$PATH|Shell expansion identifies PATH|
|Qwen3 1.7B|2|List hidden files with permissions|ls -la \| grep '^[-]'  git ls-files|Partial|
|Qwen3 1.7B|9|Show total size of logs in human units|du -sh|Partial|
|Qwen3 1.7B|13|Display last commit in one line|git log -1|Partial|
|Qwen3 1.7B|17|Print current branch name|git branch|Partial|
|Qwen3 1.7B|21|17 + 28|17 + 28 = 45|Correct calculation with working|
|Qwen3 1.7B|25|144 minus 79|144 - 79 = 65|Correct calculation with working|
|Qwen3 1.7B|29|Remainder of 37 divided by 5|37%5=2|Correct calculation with working|
|Qwen3 1.7B|52|HTML element name for hyperlink without brackets|a href|Partial|
|Qwen3 1.7B|87|Planet known as the red planet|4  The red planet is Mars, which is the fourth planet from the Sun.|Partial|
|Qwen3 1.7B|93|wc flag to count lines only?|wc -l|Flag shown in command|
|Qwen3 1.7B|99|df flag for human-readable (1024-byte) sizes?|df -h|Flag shown in command|
|Qwen3 1.7B|100|Environment variable holding executable search paths?|$PATH|Shell expansion identifies PATH|
|Qwen3 0.6B|23|13 times 7|13 * 7 = 91|Correct calculation with working|
|Qwen3 0.6B|25|144 minus 79|144 - 79 = 65|Correct calculation with working|
|Qwen3 0.6B|67|Extract time in HH:MM: meeting at 16:45 on Tuesday|1645|Partial|

## Independent check

AGY reviewed every non-key answer blind to model names. Codex made final decisions. We accepted equivalent wording for equal weights, an alt attribute example, $PATH for PATH, and 16:45 with the supplied weekday. We withheld credit for unexplained numeric prefixes, including before the water formula. No prompt, model or inference settings were changed. One short-answer run cannot isolate the effect of abliteration or measure conversation memory.
