# Design system

The look is inspired by macOS: calm glass, fine edges, quiet type. All drawings, colours and layouts are original. Nothing from Apple is copied.

| What | Where |
|---|---|
| Colours, sizes, type, motion | `src/styles/tokens.css` |
| Component styles | `src/styles/app.css` |
| Shared components | `src/components/ui.tsx` |
| Colours for urgency | `src/components/due.tsx` |
| Forms behind the New buttons | `src/components/create.tsx` |
| Lists, boards, inspector | `src/modules/records.tsx` |
| What each module shows | `src/config.tsx` |

A screen never defines its own colour, radius, shadow or duration. It uses a token.

## Glass

There are four layers.

| Layer | Used for | How |
|---|---|---|
| 1. Desktop | Behind everything | Windows blurs what lies behind the window (acrylic) |
| 2. Soft light | The whole window | Four still, soft lights in the corners: blue, violet, rose, teal |
| 3. Panels | Sidebar, tabs, content, cards | See-through, with a bright upper edge |
| 4. Floating | Menus, dialogs, command palette | See-through with a real blur of 28 px |

Rules:

- **Only layer 4 is blurred by the interface.** Such a layer exists only while it is open. The desktop is blurred by Windows, and the lights in the corners do not move, so nothing has to be redrawn while you read.
- **Settings → Glass → Quiet** uses the calmer Mica material of Windows and leaves only a breath of colour.
- Without transparency (older Windows, or **Reduce effects**), the soft light lies on a solid colour.

## Themes

Dark is the default. Both themes are designed separately; neither is the other one inverted.

| | Dark | Light |
|---|---|---|
| Character | Night blue, light edges, deeper shadows | Cool white, bright edges, soft shadows |
| Text | `#f1f2f6`, `#ccd0da`, `#b4b9c8` | `#1d1f2a`, `#474b5c`, `#585d70` |
| Accent for text / for fills | `#a8c4ff` / `#3f6fd6` | `#214cab` / `#3465cf` |

Text reaches a contrast of at least 7:1 for normal text in the content and 4.5:1 for everything else. What the glass lets through was **measured in the real window** over black, white and strong colours. From that, 95 pairs of text and background were calculated for each theme at 441 places in the window, also with a white or a glaring window right behind Everpane. All of them pass.

The theme is stored in the database and handed to the window before the first drawing, so the wrong theme never flashes.

## Colours that mean something

Colour is used sparingly, and always with a sign and words, never alone.

| Colour | Meaning | Where |
|---|---|---|
| **Red, filled** | The date has passed | Date, edge of the row, tile on Home |
| **Red** | Within 2 days. You can choose 0 to 7 days in Settings. Also the priority "Urgent" | The same |
| **Amber** | Within 7 days. Also the priority "High" | The same |
| **Violet** | On hold, or waiting for someone | The same |
| No colour | Later, or no date | |
| Blue | Selected, and what you can press | Buttons, tabs, your appointments |
| Green | Finished, or it worked | Messages, states |

Each area has one colour for its **sign** in the sidebar only, so that you find it faster. **Settings → See the colours** and the palette button on Home explain all this inside the app.

## Finding your way

- **Nine areas** in the sidebar: Home, Plan, Email, Applications, Study, Library, Tools, Expenses, Settings. Together they hold all 19 modules.
- The pages of an area are **tabs above the content**. An area remembers the page you used last.
- A number at an area counts what is late or due soon in it. Red and amber have the same meaning as everywhere.
- **New** at the top of the sidebar adds anything from any place. Every list also has its own New button, every column of a board a plus, and every row a menu with the common actions, also with the right mouse button. The quick line for typing stays.

## Type

Segoe UI Variable, which is part of Windows 11. No font files are loaded.

| Token | Size | Use |
|---|---|---|
| `--t-26` | 26 px | Greeting, main numbers |
| `--t-20` | 20 px | Module title |
| `--t-16` | 16 px | Dialog title, item title |
| `--t-13` | 13 px | Everything else |
| `--t-12`, `--t-11` | 12, 11 px | Details, labels |

Numbers in columns use figures of equal width.

## Space, shape and motion

- Spacing steps: 4, 8, 12, 16, 20, 24, 32 px. List rows are 34 px high.
- Corners: 6 px for controls, 8 px for tiles, 14 px for sheets, menus and dialogs, 18 px for the large panels.
- Motion: 110 ms for hover and press, 180 ms for panels. Only opacity and position move. **Reduce effects** and the Windows setting for reduced animation turn it off.

## Components

| Component | Notes |
|---|---|
| `Btn` | Kinds: normal, `primary`, `danger`, `plain`, `small`, icon only (with a name for screen readers) |
| `Dialog` | Native dialog: keeps the focus inside, closes with Esc or a click outside |
| `Menu` | Native popover: closes by itself, arrow keys move |
| `Seg` | Two to five choices next to each other |
| `Switch`, `Check` | A setting that acts at once, or a choice in a form |
| `Tag` | State in words. Colour only supports the word |
| `Due`, `Hold` | A date with its urgency, or "On hold" |
| `NewRecord` | The form behind every New button. Asks before it drops what was typed |
| `Note` | Information, warning, error, success |
| `Empty` | What belongs here, and the one action to start |
| `Meter` | Only for real, measured shares |
| Toast | Result of an action, with Undo where it is possible |

One primary button per view. An action is named the same on the button, in the dialog and in the message afterwards. Deleting moves to the trash and offers Undo; deleting for good always asks.

## Pointer

Everpane has its own arrow, hand, open hand and closed hand. They are SVG files used by this window only. **The Windows pointer setting is never read or changed.**

Text fields keep the text pointer, edges keep the resize pointers, and disabled controls show the "not allowed" pointer. Own pointers do not follow a pointer size or colour chosen in Windows. People who need a larger pointer can turn them off under **Settings → Everpane pointer**.

## Keyboard

| Keys | Action |
|---|---|
| Ctrl+K | Search and commands |
| Ctrl+Shift+N | Quick capture |
| Ctrl+N | New item for this page |
| Ctrl+1 to 9 | Open an area |
| Ctrl+Tab, Ctrl+Shift+Tab | Next, previous page of this area |
| Ctrl+B | Collapse the sidebar |
| Ctrl+, | Settings |
| Up, Down, Enter | Move through a list, open |
| Alt+Left, Alt+Right | Move a board card to the next stage |
| Arrow keys (Shift: 10 px) | Move the crop area |
| Esc | Close the panel or dialog |
| F11 | Full screen |
| Ctrl+/ | Show this list |
