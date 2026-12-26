# The SolidCraft plugin

It takes the file that the [web page](web-page.md) saved and makes the sizes that you confirmed **named parameters** of the open design. Then you draw the part with them: type `plate_length` where SolidCraft asks for a length. The plugin draws nothing.

**There is no release yet.** Who wants to try it builds it: see [below](#build-and-test).

## How it goes

1. In SolidCraft, open your design. On the **Model** tab, in the group **Plugins**, press **Sizes from a drawing**.
2. Press **Browse** and choose the folder of the file, often Downloads. Type the name of the file. Or open the file in a text editor, copy everything and paste it.
3. Press **Show the sizes**. A table opens beside your design. Nothing in the design is changed yet.
4. Look at the last column, **Look at this**. Double-click a row to tick or untick it. To change a name, click the row and press **Rename**.
5. Press **Make parameters**. One Undo takes all of it back.

| Take it? | |
|---|---|
| YES | It becomes a parameter, or the parameter is changed. |
| no | It can be ticked, but you have to do it. |
| - | It cannot be taken. The last column says why. |

## What it takes

- **Ticked at the start:** a size that is confirmed, not doubtful, and new in the design. All others are shown and not ticked. A size that is not confirmed, has no number, or whose text says another number than its value cannot be ticked: correct it on the web page.
- **Names** come from what you typed on the page: "plate length" gives `plate_length`. Without a name: `length_1`, `diameter_2`, `radius_1`, `angle_1`. The page does not know whether a length is a width or a height, so the plugin does not guess it.
- **The size stays as it stood on the drawing:** `2.40 in`, `3 7/16 in`, `120 mm`, `45 deg`.
- **The comment** of the parameter holds the rest: the text on the drawing, the tolerance, how many times, what was corrected or doubtful, and which drawing. SolidCraft shows it but does not calculate with the tolerance.

## The second time

Open the changed file again. The plugin finds its parameters by the mark in their comment, also when you renamed them, and shows both sizes side by side. **It changes only what you tick.** What is no longer in the file stays in the design. A parameter that did not come from pdf2sc is never changed: if it has the same name, give the row another name.

When the design changed after the table was shown, nothing is done, and you look again.

## What it may do

- In the design: list, add and change parameters. Nothing else.
- Files: it can read the folder that you choose, for that one time, and opens only the file that you name. SolidCraft asks for a folder because a plugin that works in the open design cannot ask for one file. If you do not want that, paste the text.
- No network: SolidCraft gives none to any plugin.
- It keeps the sizes of the last file in SolidCraft's settings on your computer, so that the table knows them at the next click.

At most 200 dimensions in one file, notes included.

## Build and test

It needs Rust with the target `wasm32-unknown-unknown`, `wasm-tools`, Python 3 and `solidcraft-cli` 0.68.0. [ci/install-tools.sh](../plugin/ci/install-tools.sh) gets the last two for Linux.

```sh
cd plugin
cargo test
sh package.sh target/pdf2sc
solidcraft-cli plugin check target/pdf2sc
solidcraft-cli plugin test target/pdf2sc --require-cases
python3 -I ci/clicks.py target/pdf2sc <empty folder>
```

These tests run without a window. How the form and the table look, and the right to a folder for one run, were not tested in the window of SolidCraft yet.
