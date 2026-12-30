# AI on this PC

Everpane can use a small language model that runs on your own computer, such as Qwen or Gemma. It needs [Ollama](https://ollama.com/download). It is off until you choose a model.

## Switching it on

1. Open **Integrations**, then **AI on this PC**, then **Choose a model**. Everpane starts Ollama if it is not running.
2. Choose a model. The list shows how much memory each one needs and how much is free.
3. **Switch off** in the same place removes all buttons again.

## What it can do

| Where | Button | Result |
|---|---|---|
| Email Intelligence, an open conversation | Summarise | What it is about, what is expected from you, dates |
| Email Intelligence, an open conversation | Find tasks | What you have to do, each with its sentence and day. Only the ticked ones become tasks |
| Email Intelligence, below a conversation | Draft | A proposal for your reply. You can say in a few words what it should contain |
| A task | Suggest steps | Steps to tick. Only the ticked ones become subtasks |
| A longer note | Summarise | A summary you can add to the note |
| My Documents, an open document | Summarise, or ask a question | An answer with the passage that proves it. If the passage is not in the document, Everpane warns you |

Every result is a proposal. Nothing is sent, created or changed until you take it over.

## How good are the answers?

Qwen 3.5 4B and Gemma 3 4B were tried with a few short English texts: a lecture note, a task, a marksheet, two mails and a photo. Names, numbers and dates were right in all of them, and both said so when a document did not contain the answer. Two weak points showed up:

- Gemma listed "send CV and transcript" and "no further action is required" in the same summary.
- A draft can contain sentences you did not ask for. Read it before you use it.

**Find tasks** was tried with invented mails. The question to the model was improved with the first six, so the four that came after it say more:

- Gemma 3 4B found every task in all ten. In one mail it took advertising ("Order now and save 50 percent") for tasks, once it put two tasks into one, and once it listed one twice.
- Qwen 3.5 4B got only the last four. It missed one task, an exam registration.
- Work for somebody else ("Ana collects the data") was left out each time.

Everpane drops every task whose sentence does not stand in the mail, and takes the day from the sentence, not from the model.

This is a small trial, not a proof. Languages other than English and long documents were not tried.

## Which model

| Model in Ollama | Download | Reads pictures | Tried with Everpane |
|---|---|---|---|
| `qwen3.5:4b` | 3.3 GB | Yes | Yes |
| `gemma3:4b` | 3.4 GB | Yes | Yes |
| `qwen3.5:2b-q4_K_M` | 1.9 GB | Yes | No. Needs less memory |
| `gemma3:1b` | 0.8 GB | No | No. The smallest, so expect the most mistakes |

The download sizes come from the pages of Ollama, read on 29 December 2026. A model needs its own size and about 1 GB more as free memory. The two 4B models need about 4 GB. When less is free, Everpane asks before it starts, because Windows would have to move other programs aside.

To get another model, open a terminal and enter for example:

```powershell
ollama pull qwen3.5:2b-q4_K_M
```

## Does it slow down the PC?

- While you do not click one of the buttons, no model is loaded and nothing runs.
- While it writes, it uses the processor heavily, but at low priority, so other programs come first.
- Two minutes after the last answer, the model leaves the memory.

Measured on a laptop with an Intel Core Ultra 5 125H, with short texts: the first answer took about 25 seconds, because the model has to be loaded. The next ones took 6 to 14 seconds, a photo 35 to 39 seconds. Finding tasks in a mail took 7 to 21 seconds. More in the [performance report](PERFORMANCE_REPORT.md#ai-on-this-pc).

## Privacy

- The text goes to Ollama at `127.0.0.1`, which is this PC, and nowhere else.
- Models that Ollama runs on foreign servers are not offered. In the Ollama that Everpane starts, this function is switched off completely.
- If you started Ollama yourself, your own settings of Ollama apply.
- Everpane does not store questions or answers unless you add them to a note, a draft or a task.

## When something does not work

| Message | What to do |
|---|---|
| Ollama is not installed | Install it from ollama.com, then choose a model again |
| Little free memory | Close other programs, or use a smaller model |
| The model did not fit into the free memory | The same |
| The model gave no answer for too long | Press Stop, then try a smaller model |
