# Connect Gmail

Everpane reads Gmail through Google's official sign-in. Google asks every app to identify itself, so you create a small free "client" once. It takes about ten minutes. The same steps, with links, are shown in Everpane under **Integrations**.

Everpane never asks for your Google password. If anything inside Everpane asks for it, do not enter it.

## 1. Create a Google Cloud project

1. Open <https://console.cloud.google.com/projectcreate> and sign in with the Google account whose mail you want to read.
2. Name the project `Everpane` and create it.
3. Check that this project is selected at the top of the page.

## 2. Turn on the Gmail API

Open <https://console.cloud.google.com/apis/library/gmail.googleapis.com> and choose **Enable**. Without this step the sign-in works, but reading mail fails.

## 3. Describe the app (consent screen)

Open <https://console.cloud.google.com/auth/overview> and choose **Get started**.

| Question | Answer |
|---|---|
| App name | `Everpane` |
| Support and contact address | Your own address |
| Audience | **Personal**, if it is offered. Otherwise **External** |

What the audience means for you:

| Audience | Who can sign in | How long the sign-in lasts |
|---|---|---|
| Personal | Only the account that created the project | Until you withdraw it |
| External, status Testing | Only addresses you add as test users | 7 days, then you reconnect |
| External, published | Everyone, but Google first reviews apps that read mail | Until withdrawn |

With **External**, open **Audience** and add your own address as a test user. The type cannot be changed from Personal to another one later. For another account, create another project.

You do not have to register scopes. Everpane asks for `https://www.googleapis.com/auth/gmail.readonly` during sign-in.

## 4. Create the client

1. Open <https://console.cloud.google.com/auth/clients> and choose **Create client**.
2. Type: **Desktop app**. Name: `Everpane`.
3. Copy the **client ID** (it ends in `.apps.googleusercontent.com`) and the **client secret**. Google shows the full secret only once.

No redirect address is needed. For desktop apps Google returns to this PC (`http://127.0.0.1` with a free port that Everpane opens for the sign-in only).

## 5. Connect

1. In Everpane, open **Integrations**, paste both values and choose **Save client**. They go into Windows Credential Manager.
2. Choose **Continue with Google**. Your normal browser opens.
3. Google may say that it has not verified the app. That is expected, because the app is your own. Continue only if the name is the one you entered in step 3.
4. Allow reading mail. Everpane says that Gmail is connected.
5. Choose what to read: the complete history or mail from a date, all labels or selected ones, with or without Spam and Trash. Then start.

The first reading of a large mailbox takes a while. You can keep working, stop it, or close Everpane. It continues where it stopped.

## If something goes wrong

| Message | Cause and solution |
|---|---|
| "Access blocked" or `access_denied` in the browser | With External: your address is not a test user (step 3). With Personal: you signed in with another account |
| `redirect_uri_mismatch` | The client is not of the type Desktop app. Create a new one |
| `invalid_client` | The ID or secret was copied incompletely. Use **Replace** under Integrations |
| Mail cannot be read after a successful sign-in | The Gmail API is not enabled (step 2) |
| "Google no longer accepts the saved sign-in" | The 7 days of a test app ended, you changed your password, or you withdrew access. Choose **Reconnect**. Your stored mail stays |
| Everpane reports that the permission is missing | The checkbox for reading mail was not ticked on Google's page. Connect again and tick it |

## Disconnect

**Integrations → Disconnect** deletes the saved sign-in from this PC and withdraws access at Google. You can also withdraw it at <https://myaccount.google.com/connections>. To remove everything at Google, delete the project in the Google Cloud console.

## For developers

- Code: `src-tauri/core/src/gmail/mod.rs` (sign-in, read-only client), `gmail/sync.rs` (sync).
- Flow: OAuth 2.0 authorization code with PKCE (S256), a random `state`, the system browser and a loopback redirect. Only `gmail.readonly` is requested.
- Tests run against a simulated Gmail (`gmail/fake.rs`). It is compiled only for tests and for the `simulator` feature, never into a release.
- Another provider such as Outlook would add its own client beside `gmail/`. The tables, the analysis and the interface do not depend on Google.
