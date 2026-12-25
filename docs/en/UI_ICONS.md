# Monochrome Vector Line Icons Catalog (UI_ICONS.md) - common_lib

**English** | [日本語版](../ja/UI_ICONS.md)

Catalog of all 85 monochrome vector line icons (`UiIcon`) and UI widgets provided by `desktop::ui_icons` (`egui` feature).  
Every icon is rendered purely with `egui::Painter` primitives without any external image or SVG dependencies, ensuring OS/font independence and crisp rendering on high-DPI displays.

---

## Preview Gallery

![UI Icons Gallery](../assets/ui_icons_gallery.svg)

---

## 1. Files, Trees & Search (10)

| Variant      | Visual Motif            | Typical Usage              |
| :----------- | :---------------------- | :------------------------- |
| `Folder`     | Closed folder           | Directory / folder         |
| `FolderOpen` | Open folder             | Expanded folder            |
| `FileText`   | Document                | Text / file                |
| `FilePlus`   | Document with plus      | Create new file            |
| `Search`     | Magnifying glass        | Search                     |
| `ZoomIn`     | Magnifying glass + plus | Zoom in                    |
| `ZoomOut`    | Magnifying glass + minus| Zoom out                   |
| `Outline`    | 3-level hierarchy lines | Outline / table of contents|
| `Filter`     | Funnel                  | Filter                     |
| `Sort`       | Up/down arrows          | Sort                       |

---

## 2. Layout & Window (6)

| Variant              | Visual Motif                           | Typical Usage              |
| :------------------- | :------------------------------------- | :------------------------- |
| `Sidebar { active }` | Left pane frame (tinted when `active`) | Toggle sidebar             |
| `Minimap { active }` | Right strip frame (tinted when `active`)| Toggle minimap            |
| `Maximize`           | Four corner brackets                   | Maximize / actual size     |
| `Minimize`           | Horizontal bar                         | Minimize                   |
| `Pin`                | Pushpin                                | Always on top / pin        |
| `CollapseAll`        | Inward chevrons + center line          | Collapse all               |

---

## 3. Navigation & Arrows (14)

| Variant          | Visual Motif               | Typical Usage                |
| :--------------- | :------------------------- | :--------------------------- |
| `ArrowUp`        | Up arrow                   | Move up / parent directory   |
| `ArrowDown`      | Down arrow                 | Move down                    |
| `ArrowLeft`      | Left arrow                 | Back / previous              |
| `ArrowRight`     | Right arrow                | Forward / next               |
| `ChevronUp`      | Up chevron                 | Collapse / expand upward     |
| `ChevronDown`    | Down chevron               | Dropdown / expand downward   |
| `ChevronLeft`    | Left chevron               | Previous page / scroll left  |
| `ChevronRight`   | Right chevron              | Next page / expand tree      |
| `SwapHorizontal` | Opposite horizontal arrows | Swap left/right              |
| `Home`           | House                      | Home / start view            |
| `Menu`           | Three horizontal bars      | Menu                         |
| `MoreHorizontal` | Horizontal ellipsis        | More actions (horizontal)    |
| `MoreVertical`   | Vertical ellipsis          | More actions (vertical)      |
| `ExternalLink`   | Rounded box + top-right arrow | External link / new tab   |

---

## 4. Edit, Actions & Transfer (17)

| Variant     | Visual Motif           | Typical Usage             |
| :---------- | :--------------------- | :------------------------ |
| `Pencil`    | Tilted pencil          | Edit                      |
| `Copy`      | Overlapping documents  | Copy                      |
| `Scissors`  | Scissors               | Cut                       |
| `Clipboard` | Clipboard              | Paste                     |
| `SelectAll` | Frame with inner lines | Select all                |
| `Save`      | Floppy disk            | Save                      |
| `Trash`     | Trash can              | Delete                    |
| `Plus`      | Plus sign              | Add                       |
| `Minus`     | Minus sign             | Remove / unstage          |
| `Close`     | Cross mark             | Close / cancel            |
| `Undo`      | Left U-turn arrow      | Undo                      |
| `Redo`      | Right U-turn arrow     | Redo                      |
| `Download`  | Down arrow + tray      | Download                  |
| `Upload`    | Up arrow + tray        | Upload                    |
| `Refresh`   | Circular arc + arrow   | Check update / reset      |
| `Sync`      | Dual loop arrows       | Sync / reload             |
| `Printer`   | Printer                | Print                     |

---

## 5. Status, Notifications & Help (9)

| Variant         | Visual Motif       | Typical Usage           |
| :-------------- | :----------------- | :---------------------- |
| `Check`         | Checkmark          | Checked / confirm       |
| `CheckCircle`   | Circled checkmark  | Success / ready         |
| `XCircle`       | Circled cross      | Failure / error         |
| `Info`          | Circled `i`        | Information             |
| `HelpCircle`    | Circled `?`        | Help                    |
| `AlertTriangle` | Warning triangle   | Warning / caution       |
| `Bell`          | Bell               | Notification            |
| `Lightbulb`     | Lightbulb          | Hint / guide            |
| `Sparkles`      | Four-point sparkle | Ready / highlight       |

---

## 6. Settings, Display & Theme (11)

| Variant    | Visual Motif             | Typical Usage               |
| :--------- | :----------------------- | :-------------------------- |
| `Gear`     | Gear                     | General settings            |
| `Sliders`  | Three horizontal sliders | Display / appearance        |
| `Wrench`   | Wrench                   | Tool settings               |
| `Keyboard` | Keyboard frame + keys    | Keymap settings             |
| `Eye`      | Eye outline + pupil      | Show / invisible characters |
| `EyeOff`   | Slashed eye              | Hide / mask                 |
| `Sun`      | Sun                      | Light theme                 |
| `Moon`     | Crescent moon            | Dark theme                  |
| `Lock`     | Closed padlock           | Read-only                   |
| `Unlock`   | Open padlock             | Editable                    |
| `Zap`      | Lightning bolt           | Apply / instant action      |

---

## 7. Media & Timers (8)

| Variant       | Visual Motif            | Typical Usage   |
| :------------ | :---------------------- | :-------------- |
| `Play`        | Right triangle          | Play            |
| `Pause`       | Two vertical bars       | Pause           |
| `Stop`        | Square                  | Stop            |
| `SkipForward` | Right triangle + bar    | Skip forward    |
| `VolumeOn`    | Speaker + sound waves   | Audio ON        |
| `VolumeMuted` | Speaker + cross         | Muted / OFF     |
| `Stopwatch`   | Stopwatch               | Timer           |
| `Clock`       | Clock                   | Time / history  |

---

## 8. Development & Utilities (10)

| Variant     | Visual Motif               | Typical Usage             |
| :---------- | :------------------------- | :------------------------ |
| `GitBranch` | Trunk + branch + 3 nodes   | Git branch                |
| `Diagram`   | Simple node graph          | Diagram / flowchart       |
| `Package`   | Box / cube                 | Package / archive         |
| `Cloud`     | Cloud outline              | Cloud                     |
| `Link`      | Chain link                 | Link / symbolic link      |
| `Terminal`  | Terminal frame + `>_`      | Command execution         |
| `Calendar`  | Calendar                   | Date / holidays           |
| `Star`      | Five-point star outline    | Favorite                  |
| `Bookmark`  | Bookmark ribbon            | Bookmark                  |
| `Tag`       | Price tag                  | Label / category          |

---

## Provided Widgets & Painting Functions

| Function                 | Description                                                                   |
| :----------------------- | :---------------------------------------------------------------------------- |
| `paint_ui_icon`          | Paints a monochrome line icon into a `Rect` (stroke auto-scales `1.1px–1.8px`)|
| `ui_icon`                | Allocates and draws an icon widget at the specified size                      |
| `ui_icon_heading`        | Draws a heading (`ui.heading` equivalent) preceded by an icon                 |
| `ui_icon_button`         | Draws a standard button with an icon (icon-only compact button if empty label)|
| `ui_icon_button_colored` | Draws an icon button with optional custom background/foreground colors        |
| `ui_icon_selectable`     | Draws a selectable icon label for tabs, toggles, or settings categories       |

See [EXAMPLES.md (9.1)](./EXAMPLES.md#91-egui-monochrome-vector-line-icons-desktopui_icons) for usage code examples.
