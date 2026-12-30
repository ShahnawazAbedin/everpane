# Performance report

Measured on 29 December 2026 with version 0.4.0, on a laptop with an Intel Core Ultra 5 125H and 16 GB of memory. Version 0.5.0 was compared with it on 30 December 2026, both without records. 0.5.0 started in 0.48 to 0.65 s, the first time in 1.0 s, and used 177 to 187 MB at rest with 0.2 % of one processor core. 0.4.0 started in 0.47 to 0.52 s, the first time in 1.0 s, and used 182 MB. So the new name made no real difference. Version 0.6.0 started in 0.46 to 0.51 s in six starts and used 173 MB at rest with 0.5 % of one processor core, with a few records, so the new functions did not make it slower. Every number comes from the real Windows program (release build). Nothing is estimated. Numbers marked with an older version were not measured again.

## Result

| What | Target | Measured | Met |
|---|---|---|---|
| Window visible, usual start | 2 s | 0.45 to 0.54 s in six starts | Yes |
| Window visible, first start of a new version | 2 s | 0.82, 0.86 and 0.91 s. With 0.1.0 it was once **2.5 s** | Yes, with 0.4.0 |
| Memory, open and idle | 250 MB | 169 MB empty, 179 MB with records | Yes |
| Processor, open and idle | 0.5% of one core | 0.31, 0.36 and 0.55% in three measurements | **Just about** |
| Memory in the notification area | 40 MB | 7 MB | Yes |
| Opening a module | 200 ms | 1 to 24 ms, up to 92 ms with 12,000 tasks and 5,000 subtasks | Yes |
| Search with 25,000 records | 100 ms | 4 ms, slowest 75 ms | Yes |
| Size of the installer | 60 MB | 6.8 MB | Yes |

**Most of the memory belongs to WebView2**, the part of Windows that draws the interface. Everpane itself uses 5 to 8 MB of it. Task Manager lists both under Everpane.

**What the glass costs:** Everpane needs about 20 MB more memory than 0.3.0. The new look is the likely reason: the graphics part of WebView2 is the largest, with 106 MB. At rest nothing moves or is redrawn, and Everpane itself used no measurable processor time. Windows does the blurring in its own process, which is not in these numbers.

## Conditions

- Intel Core Ultra 5 125H, 16 GB memory, Intel Arc graphics, Windows 11, plugged in.
- "Memory" is the figure Task Manager shows, added up over all seven Everpane processes.
- "Percent of one core": this processor has 18 logical cores, so 1% of one core is about 0.06% in Task Manager.
- Images and mail were measured in a test version that differs only in its simulated Gmail. A test tool was connected to it, which adds a little work.

## Starting

| Start | Time until the window is visible |
|---|---|
| First start after the program file was new | 0.91 s. 0.3.0: 1.85 s |
| The next six starts | 0.47, 0.54, 0.45, 0.46, 0.46, 0.48 s |
| First start after an update from 0.3.0 by the installer | 0.82 and 0.86 s |
| The five starts measured with 0.3.0 | 0.63 to 0.78 s |
| Six more, one at a time over some minutes, 0.2.0 | 0.60 to 0.94 s |
| First start of a new program file, 0.1.0 | 1.8 and 2.5 s |
| Six starts while the PC was busy with other programs, 0.1.0 | 0.6 to 1.6 s |

A slower first start is probably Windows checking the new program file. This was not proven. How busy the PC is also matters, so part of the difference to 0.3.0 may be chance.

The first start after an update from 0.2.0 or older also converts the database. With 0.3.0 this took 1.2 s, and 6.8 s in another test while the PC was building software.

**A true cold start, right after switching the PC on, was not measured.** That needs a restart. Expect it to be slower than the usual start.

## At rest

| State | Memory | Processor, one core |
|---|---|---|
| Open, empty | 169 MB. 0.3.0: 148 MB | 0.36 and 0.55% |
| Open, empty, with the welcome window of the very first start (0.2.0) | 156 to 159 MB | 0.1 to 0.6% |
| Open, with records | 179 MB. 0.2.0: 164 MB | 0.31% |
| Minimized | 167 MB. 0.1.0: 126 MB | 0.13% |
| Closed, waiting for a planned reminder | 7 MB | 0.0% |
| Started with Windows, never opened (0.2.0) | 2 MB | 0.0% |

Closing without a planned reminder ends Everpane completely.

## While working

One session with a test tool attached, step after step, so each line includes memory from the steps before it. The mail step came first.

| Action | Time | Highest memory | Processor, one core |
|---|---|---|---|
| Read and analyse 251 simulated messages | 0.5 s | 277 MB | 33% |
| Open a 24-megapixel photo | 0.6 s | 327 MB | 51% |
| Resize it to 1920 pixels | 0.2 s | 333 MB | 51% |
| Reach a 200 KB target size | 0.2 s | 333 MB | 51% |
| Convert 12 photos of 12 megapixels to WebP | 7.1 s | 431 MB | 96% |
| After leaving Image Studio | | 332 MB | 1% |
| Minimized after this session | | 269 MB | 0 to 1.5% |

After heavy work WebView2 gives memory back slowly. Everpane itself returned from 119 MB to 18 MB at once.

**The mail figure says nothing about the real Gmail.** There, your connection and Google's limits decide the speed, and a large mailbox takes minutes or longer. Everpane reads in small groups to keep memory low, but this was not tested with a very large mailbox.

## Word, PDF and Markdown

With short documents of one page. The installed Microsoft Word does the work, and starting it takes most of the time.

| Action | Time |
|---|---|
| Two files to PDF, in the real window | 3.1 s |
| Three files to PDF, one of them damaged | 1.8 to 8.7 s |
| One PDF to Word, same layout | 1.6 to 3.3 s, once 11 s while other tests ran |
| One PDF to Word, text only, without Word | too fast to measure |
| Stop a conversion | 0.5 to 0.7 s |

Long documents were not measured. Word is closed again after each job.

## My Documents

Measured with 0.3.0. Four files (a PDF, a photo, a scan of 802 KB, a text) were added in 33 ms. 1.2 s later their text was read and searchable, including text recognition in both pictures. Large collections were not measured.

## AI on this PC

Measured with 0.3.0. Real answers from both models, with short texts. The processor does the work, and other programs were open.

| Question | Qwen 3.5 4B | Gemma 3 4B |
|---|---|---|
| Summarise a note, first answer, with loading the model | 24 and 25 s | 23 s |
| Summarise a conversation of two mails | 12 s | 10 s |
| Draft a reply | 9 and 14 s | 12 s |
| Suggest steps for a task | 6 to 14 s | 6 s |
| Answer a question about a marksheet | 10 and 11 s | 8 s |
| Describe a photo | 39 s | 35 s |
| Writing speed | 8 to 11 tokens a second | 13 tokens a second |
| Memory of the model while it is loaded | 3.6 GB | 3.6 GB |

- Starting Ollama and listing the models took 2 to 8 s, and up to 30 s while the PC was building software.
- **With 3.2 GB of free memory, Qwen 3.5 4B did not fit.** The test was stopped when 0.3 GB was left. With 4.1 GB it worked, and 0.6 GB was the lowest value.
- Long texts take longer. This was not measured.
- After the last answer the model leaves the memory, and Everpane itself needs no more than before.

## With 20,000 records

12,000 tasks, 4,000 notes and 4,000 papers, then the same with 5,000 subtasks added to 1,000 of the tasks:

| Action | 20,000 records | With 5,000 subtasks |
|---|---|---|
| Open Tasks, first 200 shown | 65 ms, slowest 71 ms (0.3.0) | 76 ms, slowest 92 ms |
| Open Knowledge Vault, first 200 shown | 30 ms, slowest 42 ms (0.3.0) | |
| Open one task with its subtasks | | 2 ms, slowest 4 ms |
| Collect everything for Home | 66 ms, slowest 89 ms (0.1.0) | 67 ms, slowest 70 ms |
| Work out what is late, urgent, soon and on hold | | 52 ms, slowest 74 ms |
| Search, common word | 8 ms, slowest 13 ms (0.1.0) | 4 ms, slowest 75 ms |

The database with 20,000 records takes 20 to 24 MB.

## Problems found by measuring, and fixed

| Problem | Before | After |
|---|---|---|
| The first opening of a module waited for no reason | about 300 ms | 4 to 17 ms |
| The interface did not notice that it was minimized | 3.1% of one core | 0.6% |

## Why it stays light

- Only the open module exists. Others are loaded when you open them and removed when you leave.
- Nothing asks repeatedly for changes. Everpane sleeps until the next reminder is due.
- Lists load in pages. Pictures are worked on one at a time and released when you leave Image Studio.
- A model is loaded only after a click, and leaves two minutes after its last answer.
- With the window closed, the interface is gone. Only the small reminder part stays, and only if a reminder is planned.

## Not measured

- Start after a restart of the PC, and use on battery.
- A real Gmail account and a very large mailbox.
- Several hours of continuous use.
