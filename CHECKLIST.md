# Latest pass: version 1.1.3 Linux and Windows packages

-88. "Create theme" now always opens a brand-new theme, even when a custom theme is selected. The selected palette is only a starting point; origin stays None so Save appends a new custom theme instead of overwriting the selected one, and Remove theme stays disabled. New themes get a non-colliding default name such as "My theme 2" (ui_dialogs.rs open_new_theme_editor, theme.rs fresh_theme_name). A screenshot with a custom theme selected confirmed the editor opens as "My theme".
-89. Version bumped to 1.1.3 everywhere visible. cargo test passes 46/46. Linux package rebuilt and installed: dist/tagrename-1.1.3-linux-x86_64.tar.gz SHA-256 c460025354f1253d8f19b1fd9bfd9dc1d68f31846102a067cfa4c3e8876001d8; installed /home/steven/.local/bin/tagrename SHA-256 52a2520d8ee44e6d795ec8f033744afaba6e7a0c52bda454b5eb23efb2d3a1cb. The binary contains "Tag:Rename 1.1.3".
-90. Windows 1.1.3 packages were built in the Windows VM from the synced source tree: Z:\Tag-Rename-1.1.3-windows-x64.zip SHA-256 a61d53fea864eb47878d57534c11cd6a73c11a9594365d30b16831f4fb19e7bb and Z:\Tag-Rename-1.1.3-setup.exe SHA-256 d0c7215c9184d85bae3de0d8fe212179bf24bd91bdf9a6b38a00796756c733a3. Inno Setup reported a successful compile and verify-windows.ps1 installed the setup silently: shortcut, target, icon, installed EXE, config directory and running app all verified.

# Earlier pass: version 1.1.2 Linux package

-81. The hex colour boxes in Create theme are editable again; only their swatches open the in-app Colour picker. Editing a hex value, dragging in the picker, using its RGB fields, switching Dark/Light, or generating opposing colours now previews that palette in the whole app immediately (theme.rs preview/clear_preview, ui_dialogs.rs).
-82. Cancelling Create theme, closing it with its X, exporting while it is open, or cancelling the Colour picker restores the palette that was active before the change. Save/Remove keep the new palette. Preview is never written to themes.json.
-83. The new icon is now also drawn in the app's own title bar beside "Tag:Rename", so the updated artwork is visible even where the desktop shell caches launcher icons. Installed hicolor PNG/SVG assets still match the regenerated files byte for byte.
-84. Version bumped to 1.1.2 everywhere visible. cargo test passes 46/46. Linux package built and installed at the person's request: dist/tagrename-1.1.2-linux-x86_64.tar.gz SHA-256 1c4819f5a4484814330df01ef0ada84b8790230c735d9752c77a749a7fd08e73; installed /home/steven/.local/bin/tagrename SHA-256 a89d01f4e9250316a84eb655646ea5879b3cc96628ea6f84ea55811a06c8f50c. The binary contains "Tag:Rename 1.1.2", and screenshot runs showed the editable hex boxes and instant Dark/Light previews in the Create theme panel.
-85. Windows packages remain at 1.1.0 (not rebuilt). The Windows build tree and host rebuild/verify scripts were synced to 1.1.2 for a later VM rebuild.
-86. Selecting Dark or Light in Create theme now switches the whole app to that mode instantly, before Save. theme::set_preview_mode keeps the mode switch working even while a hex field is mid-edit; TAGRENAME_EDITOR_MODE=dark|light stages the same state for screenshots.
-87. Generate dark colours from light / Generate Light colours from Dark no longer rotates hues by half a turn. Each generated colour keeps its source hue and a related saturation, with only brightness moved into the other mode's range, so the result reads as the same theme in the opposite lightness (theme.rs, with a hue-preservation test).

# Earlier pass: version 1.1.1 Linux package

-76. Clicking either a hex colour box or its swatch in Create theme now opens an in-app Photoshop-style Colour picker: saturation/value square, vertical hue strip, hex and RGB fields, old/new swatches, and OK/Cancel. HSV conversions round-trip every `#RRGGBB` value, and the picker targets the exact dark/light field it was opened from (ui_dialogs.rs).
-77. Custom theme cards no longer draw the enabled tick — the accent border already shows selection. Custom cards instead have a small pencil at the top right; clicking it opens that theme in Create theme, where it can be edited, exported or removed. Built-in cards keep the tick (ui_dialogs.rs).
-78. The app icon was replaced from /home/steven/Documents/tagrename2.svg: tagrename.svg plus 16/32/48/64/128/256/512 PNGs and a six-size ICO were regenerated in assets/. The installed 256 PNG and scalable SVG match those assets byte for byte.
-79. Version bumped to 1.1.1 in the title bar/About dialog, Cargo files, package READMEs, PKGBUILD, package-windows.bat and tagrename-installer.iss. cargo test passes 44/44. Linux package rebuilt and installed at the person's request: dist/tagrename-1.1.1-linux-x86_64.tar.gz SHA-256 8790d06d19b425be37b654831c0a754d880221606e7bc0121ed99a8a66a228fa; installed /home/steven/.local/bin/tagrename SHA-256 ba5fc4122370085ecd2879c5909f89fd2cd7d2695d871105d77ca7927b901b3f. The binary contains "Tag:Rename 1.1.1", and a screenshot run opened the colour picker over the Create theme panel.
-80. Windows packages remain at 1.1.0 as requested (not rebuilt). The Windows build tree and host rebuild/verify scripts were synced to 1.1.1 for a later VM rebuild.

# Earlier pass: version 1.1.0 Linux package

-73. Version bumped to 1.1.0 for the custom-theme feature and Slab light-text change. Updated Cargo.toml/Cargo.lock, the title bar and About dialog, both package READMEs, PKGBUILD, package-windows.bat, tagrename-installer.iss and the Windows host rebuild/verify scripts. cargo test passes 42/42.
-74. Linux package rebuilt and installed at the person's request: dist/tagrename-1.1.0-linux-x86_64.tar.gz SHA-256 0fd3aa856be4b981696e9a35acd7ca1cdb135068f340a8cd924c26627743cfff; installed /home/steven/.local/bin/tagrename SHA-256 4c35862abe49dce6d8138c9a41fc2aefbb29dd8be8d198a4e2433c698fe161a4. The binary contains "Tag:Rename 1.1.0", and a screenshot run opened the Appearance window showing the Import and Create theme buttons.
-75. Windows packages were intentionally left at 1.0.1. The Windows build source tree and its host scripts were synced to 1.1.0 so a later VM rebuild can produce matching packages.

# Earlier pass: custom themes and Slab light text

-69. Slab's light text is now #2F2F2F (was #504945); the dark palette is unchanged. Updated the Slab colour test (theme.rs).
-70. The Appearance window now has right-aligned Import and Create theme buttons beside the Theme heading. Clicking Create theme with a custom theme selected edits it; with a built-in selected it starts a new theme from those colours. A custom theme card says "Custom" instead of "Built in" (ui_dialogs.rs).
-71. The Create theme panel has a Name field, Dark/Light buttons showing which mode is being edited, Background/Text/Accent rows with a colour swatch beside each #RRGGBB box, a "Generate dark colours from light" / "Generate Light colours from Dark" button that builds a complementary opposing palette, and a bottom row with Remove theme on the left and Export / Cancel / Save theme on the right (ui_dialogs.rs, theme.rs).
-72. Custom themes are appended after the eleven built-ins, so saved numeric theme indices keep their meaning. They persist in ~/.config/tagrename/themes.json (or %APPDATA%/Tag-Rename/themes.json on Windows). Export/Import use small in-app path panels defaulting to that config folder; exported files contain one theme as JSON, and Import also accepts a themes.json-style array. cargo test passes 42/42.

# Earlier pass: Slab theme

-57. Added Slab to View > Appearance, between GitHub and High Contrast, as the ninth theme (index 8, so existing saved choices keep their meaning). Light: background #8b8b8b, contrasting surface #818181, text #504945, accent #f37135. Dark: background #403d3d, contrasting surface #4f4c4c, text #d5c4a1, accent #f37135. The remaining dim text and accent/shadow colours are sampled from the supplied screenshots (theme.rs).
-58. Checked with local screenshots shots/slab-dark.png and shots/slab-light.png; their dominant colours match the requested backgrounds and contrasting surfaces. cargo test passes 35/35. Packages were rebuilt afterwards; see the packaging pass below.

# Latest pass: Format Track # xx/xx round trip

-62. Fixed the reported case where Format Track # to 0x skipped files whose track displayed as "01/14". A reader splits that into track "01" plus total "14"; the old comparison only looked at the two halves and the old 0x rule kept the total, so the result looked unchanged and no file was written. x, 0x and 00x now clear the embedded total, and the unchanged check compares the displayed "01/14" pair (tools.rs apply, ui.rs format_track).
-63. xx/xx -> 0x -> xx/xx now round-trips at the `apply()` level: "01" -> "01/14" -> "01" -> "01/14". Tests: 37 passed, including track_formats_round_trip_between_plain_and_xx_xx and clearing_track_total_removes_the_slash_from_mp3 (which checks the raw ID3v2 TRCK frame). A second save-path bug was found before packaging; see -64.

# Latest pass: Format Track # xx/xx save

-64. The remaining 9-of-14 symptom came from the MP3 writer: after lofty wrote TrackNumber and TrackTotal, write_id3v2_track_text rewrote TRCK with only the padded number ("01"), silently dropping "/14". So xx/xx never persisted on padded tracks and a later 0x had no total to remove. The raw writer now includes "/total" when Field::TrackTotal is checked. Added saving_xx_xx_keeps_the_total_in_mp3; 38 tests pass.
-65. Linux package rebuilt and installed with both fixes: dist/tagrename-1.0.0-linux-x86_64.tar.gz SHA-256 7ace6869e589e10f71274d72aa93dc70e2ca3239ced836ed3b59d42a9fc6e727; installed /home/steven/.local/bin/tagrename SHA-256 91bdfedafd847def54db708f5426c7bb968a2206938d850c8bb189fd402e8cfa. An app that was already open keeps the old inode, so it must be restarted to use the fix. Windows packages still need one more rebuild with this save fix.

# Latest pass: version 1.0.1

-66. Version bumped to 1.0.1 so the track-format fixes are visible. Updated Cargo.toml/Cargo.lock, the title bar and About dialog, both package READMEs, PKGBUILD, package-windows.bat, tagrename-installer.iss and the Windows rebuild/verify helper scripts. cargo test passes 38/38.
-67. Linux 1.0.1 package rebuilt and installed: dist/tagrename-1.0.1-linux-x86_64.tar.gz SHA-256 a4366389e738d027243448d6ef80771f5ce5879f795a6c38dabeacb03fe54986; installed /home/steven/.local/bin/tagrename SHA-256 da88cd44f44018bd667d52f2a78e03f13da747da775533ab66747378089251e6. The binary contains "Tag:Rename 1.0.1". The user confirmed the xx/xx -> 0x fix after closing and reopening the app.
-68. Windows 1.0.1 packages rebuilt in the VM: Tag-Rename-1.0.1-windows-x64.zip SHA-256 13e2f45fdb9bc292228dc197729a8723b9b3b0fa629f47ab76754d302750d088 and Tag-Rename-1.0.1-setup.exe SHA-256 7ba4115eac5a9043ff837c7abd3a62dd557c4e7c7f79406c66205e449c9e47c1. Installer, Start Menu shortcut, config folder and app launch verified; shell label "Open with Tag:Rename", command and all 22 extensions verified. The sample WAV launch loaded 2 files with 1 selected, and the EXE contains "Tag:Rename 1.0.1". A Windows Open File security warning for the new setup.exe was accepted during verification.

# Earlier pass: package shell menus and Slab theme

-59. Linux package rebuilt and installed: dist/tagrename-1.0.0-linux-x86_64.tar.gz SHA-256 abc35c87e2c616dfbdb5ee9a56e8ac2a00190e6cdfc2a91ea5bca71f1076edd6; installed /home/steven/.local/bin/tagrename SHA-256 04e5c563baf475ad85935c3687dd370609f72231b4c188239628cd7b3827085b. Desktop entry has Exec=... %f and the music MIME types; opening one WAV loaded both files and selected the clicked one.
-60. Windows packages rebuilt in the VM from commit ebca12e: Tag-Rename-1.0.0-windows-x64.zip SHA-256 f4cdc817fac386779d9634dbd51a65e2102bc46d90a8dcf0fe5be40010ee132a and Tag-Rename-1.0.0-setup.exe SHA-256 3fa47470c5d134dd180b98a5366701e03e1e60a7b4164ee1c7ed0d3a95d90378. Installer, Start Menu shortcut, config folder and app launch all verified.
-61. Windows shell menu verified in the installed registry: HKCU Directory\shell\TagRename has label "Open with Tag:Rename" and command "{app}\Tag-Rename.exe" "%1"; all 22 music extensions are present with the same command. Opening a sample WAV loaded its whole folder (2 files, 1 selected) and showed the Slab dark palette. The host-only rebuild script now cd's to Z:\tagrename-windows-build before invoking cargo, because PowerShell's PSDrive location alone was not inherited by cmd.exe.

# Earlier pass: modern dark mode, cover art buttons

-55. Modern dark mode is the default: the Default theme's dark palette is a charcoal (#0f1115 background, #171a21 panels, blue #5b8cff accent) and the colour scheme starts on Dark instead of System (theme.rs, main.rs). Light and the other themes are unchanged. Checked in app/shots/dark-now.png.
-56. Cover art boxes: the size text (e.g. "920 x 549, PNG") sits on its own line, and Delete / Set from file art / Remove / Save to File sit on the row under it (ui_tabs.rs cover_panels). Checked in app/shots/dark-cover.png. mechanics.json values are unchanged.

-52. The notification box (toast, ui_layout.rs toast) sizes to its text and sits above the status bar (TOAST_ABOVE_STATUS), instead of over it. Checked in app/shots/round-43b.png.
-53. Removed the "Rename variables" legend from the Rename Files tab, the "File name variables" legend from the Get Tags from File Name tab, and the note in the Multi File Tag Editor tab (ui_tabs.rs).
-54. Folder / File cover art buttons (Delete, Set from file art, Remove, Save to File) are 8 pt (COVER_BUTTON_PT).
-55. Cover art is larger: the two frames are 194 px wide (176 px picture), so the boxes reach down to the line under the tools bar (COVERS_COLUMN_WIDTH 396). Checked in app/shots/round-43.png.
-56. mechanics.json and MECHANICS.md are unchanged (layout and text only). rebuild_check and the Craft Anything question tools were not in this session.

# Latest pass: Appearance window, ten themes, rounded window, Inter font

-44. View > Theme is replaced by View > Appearance. It opens a window with two sections: Colour scheme (System, Light, Dark) and Theme (Default, Everforest, Gruvbox, Nord, Tokyo Night, Dracula, Solarized, GitHub, High Contrast, Spotty). Each theme has a light and a dark version; the choice is saved to ~/.config/tagrename/appearance.txt as "<theme> <scheme>" (ui_dialogs.rs appearance_window, theme.rs).
-45. Colours for the seven named themes were sampled from the person's screenshots (attachments/picture-43 to 58) and checked against the usual palettes for those themes. Default is the Aurral theme (black and white); High Contrast and Spotty keep their old dark colours and gain a light version. Catppuccin, Rosé Pine and Flexoki (in the screenshots, not on the list) are not included. White, Midnight, Sepia and Modern Dark are gone.
-46. The window is borderless and see-through outside its rounded corners (main.rs with_decorations(false), with_transparent(true), clear_color). The app draws its own 30 px title bar (drag to move, double-click to maximise, minimise / maximise / close buttons) and resize zones on the edges and corners (ui_layout.rs window_chrome, window_edge). The status bar has rounded bottom corners. The corners stay rounded even when the tiling desktop reports the window as maximised.
-47. Windows use a 12 px corner radius: the Tag Editor frame and its title strip (ui_tageditor.rs), the dialogs (egui window radius), the notification box.
-48. The app font is Inter (app/fonts, SIL Open Font License, OFL-Inter-LICENSE.txt), used for all text including the Monospace family (theme.rs install_fonts).
-49. Colour scheme System follows the operating system's light or dark setting when it reports one; otherwise it uses dark.
-50. Screenshot knobs: TAGRENAME_THEME=<index> and TAGRENAME_SCHEME=<0 System, 1 Light, 2 Dark>; TAGRENAME_APPEARANCE=1 opens the Appearance window. Checked with app/shots/appearance-dark.png, appearance-light.png, now.png and editor-rounded.png; corner pixels are transparent.
-51. mechanics.json and MECHANICS.md are unchanged: this pass changes only the look. rebuild_check and the Craft Anything evidence and question tools were not in this session, so nothing was checked through them.

# Latest pass: track numbers keep their leading zero

-41. "01" track numbers no longer turn into "1" on save. lofty stores the track as a number, so an MP3 saved as "03" read back as "3". After the normal save, save_fields (data.rs) now writes the ID3v2 TRCK frame as text when the track has a leading zero (write_id3v2_track_text). Test saved_track_keeps_its_leading_zero_in_mp3 passes; cargo test 28/28.
-42. Dark mode is the start-up theme (Modern Dark). Screenshot app/shots/dark-track.png checked. It has no files loaded, so the track column was not seen on screen; the fix is covered by the test.
-43. mechanics.json and MECHANICS.md are unchanged. rebuild_check was not available in this session.

# Latest pass: Format Track # rules from the person's guide

-38. Tools > Format Track # now follows the person's guide (attachments/picture-39.png): x gives a plain number ("01" -> "1"), 0x two digits ("1" -> "01"), 00x three digits ("1" -> "001"), xx/xx "01/01" with the checked-file count, and xx two digits with the total removed. x, 0x and 00x keep the total (tools.rs apply, pad_number). Unit test format_track_rules_follow_the_guide passes. mechanics.json "track formats" now cites the guide (estimated: true).
-39. Screenshot check: app/shots/now.png shows the dark-mode Tag:Rename window (not the original).
-40. Not run this pass: rebuild_check and the Craft Anything evidence tools were not in this session. The Format Track menu itself was not opened in a screenshot.

# Latest pass: Windows packaging path

-34. Windows packaging: app/package-windows.bat builds the release program and writes dist/Tag-Rename-1.0.0-windows-x64.zip (program, package/README-windows.txt). It has to run on a Windows PC with Rust and the Visual Studio build tools.
-35. Windows compile fix: the Play File fallback in ui.rs (play_file) now opens files with the Windows shell and has an explicit type for other platforms; the Windows target compiled past it.
-36. Cross-compiling from this Linux sandbox did not produce a .exe: the Windows standard library installed, but the final link failed (raw-dylib system libraries not found through the zig linker, and no mingw dlltool). Not solved; the .bat on Windows is the working route.
-37. Linux build passes (app/build.sh), screenshot run saved app/shots/now.png. mechanics.json is unchanged.

# Earlier pass: modern dark theme, faster Open, deployable package

-29. Modern Dark is the default theme (theme.rs). Darker dialog and panel surfaces, a softer accent and rounder corners. The old "Dark" palette is renamed; View > Theme keeps the same six entries.
-30. Open reads the folder on a background thread (ui.rs load_folder, scan_folder_rows). The list fills when the scan lands. Measured: window-thread wait 32 ms to 0 ms on a 1,200-file folder. Tests now wait for the scan (ui.rs and ui_layout.rs settle).
-31. Release build tuned (Cargo.toml): level 3, thin LTO, one codegen unit, stripped. Debug builds use level 1 with optimised dependencies. A cold release build takes about 5.5 minutes.
-32. Deployable package: app/package.sh writes app/dist/tagrename-1.0.0-linux-x86_64.tar.gz with a checksum. It holds the program, icon, menu entry, install.sh (per user, --uninstall available) and README.txt (package/).
-33. MECHANICS.md and mechanics.json are unchanged: the decompile tools were not in this session, so nothing was re-read (see MECHANICS.md, Pass 12). rebuild_check was not available either.

# Earlier pass: full-screen Tag Editor alignment

-27. Full-screen Tag Editor lines up on the right. The window's own frame was 21 px narrower and 6 px shorter than the screen, so the top bar, fields, Art box and bottom row stopped at different edges. Full screen is now an area that covers the whole app (ui_tageditor.rs show); windowed keeps the window and measures the gap between its layout area and its drawn frame (TagEditor.slack). The body's fields and Art box are placed in exact rectangles (body), so the Art box, the File box, Clear All, the divider and the bottom row all end on the same right edge, with a 12 px margin on each side. The top bar runs edge to edge with its caption at the same 12 px margin. The bottom row keeps its 24 px clear of the resize grip only when windowed.
-28. Checked with screenshots: app/shots/full-after4.png (General), full-tab1.png (MetaBrainz), full-tab4.png (Lyrics), multi-full.png (multi-file), win-dbg2.png (windowed). Screenshot knob: TAGRENAME_EDITOR_FULL=1 opens the editor full screen. mechanics.json and MECHANICS.md are unchanged (layout only). The decompiler and rebuild check tools were not available in this session, so rebuild_check was not run.

# Earlier pass: dark start, Tag Editor top bar and bottom row

-23. The app starts in a dark palette: a saved light palette (theme.txt, Sepia) is no longer applied at start; View > Theme still offers all six (main.rs).
-24. Tag Editor top bar ends on the window's drawn right edge, aligned with the body, so the close and full-screen buttons are no longer 11 px past it (ui_tageditor.rs show).
-25. Tag Editor bottom buttons: a 40 px band with the buttons centred in it, and the right-hand group pulled 24 px in so Save and Next is clear of the resize grip (ui_tageditor.rs body). Checked with app/shots/now-r34.png.
-26. mechanics.json is unchanged; the decompile tools were not in this session, so no function was re-read (see MECHANICS.md, Pass 14).

# Earlier pass: Tag Editor bar, bottom buttons, speed

-17. Tag Editor speed: the picture boxes (Tag Editor Art, Folder cover art, File cover art) no longer re-read and fully decode the picture on every redraw. Each picture is decoded once into a texture; the size shown under it comes from that texture (ui_tageditor.rs art_panel, ui_tabs.rs cover_panels). Each texture is keyed by its data, so a newly added or replaced picture shows at once (before, the editor kept the first picture it drew for a file). Checked with a --screenshot run on a test album with folder.jpg (app/shots/now.png).
-18. Tag Editor top bar: runs edge to edge across the window; the caption and the full-screen and close buttons sit at the drawn right edge (ui_tageditor.rs show, RIGHT_OVERHANG).
-19. Tag Editor bottom buttons: both groups sit in one fixed 30 px row, so the left and right buttons share a centre line (ui_tageditor.rs body). The right group is pulled in from the window edge to match the left (ROW_RIGHT_GAP). The body has a 12 px side inset on both sides (BODY_INSET). The Lyrics box stops above the button row (lyrics_tab).
-20. The window's layout area runs about 9 px past the frame it draws (measured in the screenshot log). The fixed RIGHT_OVERHANG accounts for it. Measuring the frame each frame was tried and made the window shrink, so it was dropped.
-21. mechanics.json and MECHANICS.md are unchanged: this pass changes layout and speed only. The decompiler and rebuild check tools were not available in this session, so no function was re-decompiled and rebuild_check was not run.
-22. Not done yet: the file list still sorts and filters every row on each redraw (ui.rs visible_rows). It is a smaller cost than the picture decoding but grows with the library size.

# Earlier pass: cover art, Case options, Tag Editor bar

-13. Cover art shows again. The image decoder was built without JPEG support, so the Folder and File cover boxes and the Tag Editor's Art box showed the size text but no picture. Cargo.toml now enables the JPEG, GIF and BMP decoders as well as PNG. Checked with a screenshot of a test album with a folder.jpg and embedded JPEG art (app/shots/v2-editor.png, app/shots/v2-main.png).
-14. Rename Files, Multi File Tag Editor and Get Tags from File Name: the "Case:" options now sit under the checkbox, in two columns (lower / UPPER, then Capitalize First Letter / Capitalize first word), as in the original's Case box. They no longer run to the right, so the cover art stays on screen. Checked with TAGRENAME_CASE=1 (app/shots/v3-case.png). Screenshot knob: TAGRENAME_CASE=1 ticks "Case:".
-15. Tag Editor top bar: the bar now has the same 8 px side inset as the fields below it, so its ends, the caption and the X line up with the body instead of running 8 px past it (ui_tageditor.rs show).
-16. mechanics.json and MECHANICS.md are unchanged: none of these changes touch a game-like value from the original, and no function was re-decompiled this pass (the decompiler tools were not available in this session).

-9. File list columns can be changed: drag a header's right edge to resize a column (30 px minimum), drag a header to move it to a new place (a blue line shows where it lands), and the list scrolls sideways when the columns are wider than the window. View > Columns lists all twelve columns with a tick for each shown one (the last shown column cannot be hidden), and Reset Columns restores the default order, widths and visibility. The layout is saved to ~/.config/tagrename/columns.txt (ui.rs load_columns/save_columns; ui_layout.rs file_list_body). Checked with a --screenshot run (app/shots/cols-2.png); the drag, resize and menu clicks were not driven by a test, so they are unverified in a live window. mechanics.json is unchanged: the original's default column set and order are not in the binary (see MECHANICS.md, File list columns).

# What the latest pass changed

-12. Tag Editor top bar matches the theme: the bar was a fixed blue (the old Windows caption colour) and now uses the active palette's panel colour, with the caption, window icon and X in the theme's text colour, a hover tint from the palette and a thin separator line under the bar (ui_tageditor.rs show). Built, and checked with a screenshot run that opens the editor on a folder (app/shots/topbar-editor.png). The drag, edge resize and icon click are still not driven by a test.

-11. Tag Editor top bar: holding and dragging the bar moves the window (ui_tageditor.rs, the bar's drag handle and TagEditor.pos; the window is pinned there while dragged and stays where it was dropped). The caption and the full-screen and close buttons are centred on the bar's 26 px line, and the close cross is drawn as two lines, so nothing sits high or low (checked with app/shots/after-bar.png; the drag itself was not driven by a test). The View > Theme choice is saved to ~/.config/tagrename/theme.txt and read back at the next start (theme.rs saved_index / save_choice, unit test the_chosen_theme_is_remembered_for_the_next_start). Screenshot runs keep the Dark default. mechanics.json is unchanged; no function was re-decompiled this pass.

-10. Tag Editor window (single and multi-file): it can be moved (drag its body) and resized from any edge, with a minimum size of 560 x 440. The top bar has a window icon that toggles full screen and back, next to the X. Each opening is centred in the app at the size the window was last left at (ui_tageditor.rs show, Dialogs.editor_size in ui_dialogs.rs). Built and checked with a --screenshot run (app/shots/resize-check.png); dragging, edge resizing and the icon click were not driven by a test.

-8. Cover art boxes keep one size: the Folder and File cover frames now reserve a fixed-height body (picture height + 100 px, ui_tabs.rs, cover_panels), so a box with a picture, a caption and buttons no longer grows taller than an empty one. Checked with --screenshot runs of an empty pair and of a folder with a picture (app/shots/empty-both.png, folder-filled.png). The Dark theme is still the default. mechanics.json is unchanged.

-7. Tag Editor, MetaBrainz, ReplayGain and Sorting tabs: every field is in one single column, each with its label, the Art box stays on the right (ui_tageditor.rs, the `matches!(ed.tab, 1 | 2 | 5)` branch). Checked with TAGRENAME_EDITOR_TAB=1 and 5 screenshots (app/shots/tab1-single.png, tab5-single.png). Test files were copies in /tmp/opencode/tagtest. mechanics.json is unchanged.
-6. Folder cover art card on the main screen: the red "folder.jpg" name under the picture is gone, and the placeholder no longer says "(folder.jpg)". The card now shows the picture's size and format under it ("1200 x 1200, JPEG", or PNG), the same line the File cover art card shows, with the same button row below (ui_tabs.rs, cover_panels). Checked with TAGRENAME_FOLDER and TAGRENAME_NO_EDITOR=1 screenshots (app/shots/folder-now.png). The Dark theme is still the default. mechanics.json is unchanged.

-5. Tag Editor fills the screen: it spans from the left edge to the right edge and down to the bottom of the window (no gap, no status bar strip). Its padding sits inside that area, the bottom buttons sit on the bottom edge, and a long Comment scrolls inside a fixed-height box instead of pushing the fields down (ui_tageditor.rs).
-5. MusicBrainz and ReplayGain tabs: all four fields of each section are in one row, each with its label, the Art box on the right (ui_tageditor.rs).
-5. Scale: the whole interface is drawn at 80% of the previous size (theme.rs, UI_ZOOM = 0.8). The "Rename variables" and the tab notes stay at 9 pt on screen (ui_tabs.rs, LEGEND_PT = 9 / UI_ZOOM). The mechanics sheet is unchanged; this pass changed layout only, no function was re-decompiled.

-4. Variables text is 9 pt on all three tabs: the "Rename variables:" and "File name variables:" headings, the variable lists and the notes all use one size, `LEGEND_PT` = 9.0 (ui_tabs.rs). The Multi File Tag Editor note, which was 19 pt, now uses the same 9 pt. Checked with the Rename Files, Multi File Tag Editor and Get Tags from File Name screenshots. mechanics.json values are unchanged.

-3. (Superseded by -4) Rename and File name variables text is back to the original's size: the "Rename variables:" and "File name variables:" headings are 11 pt, the variable lists 8.5 pt and the notes 9.5 pt (ui_tabs.rs). The variable lines sit about 10 px apart, as in the original. Checked with the Rename Files and Get Tags from File Name screenshots. mechanics.json values are unchanged.

-2. (Superseded by -3) Tools bar text was made twice as large: the "Rename variables:" and "File name variables:" headings are 22 pt (were 11), the variable lists 17 pt (were 8.5) and the notes on all three tabs 19 pt (were 9.5). The Rename Files variables sit in a grid of three columns that splits into two rows; the File name tab keeps its three columns on one row. Checked with TAGRENAME_TAB=0/1/2 screenshots.

-1. Folder tree: folder names have no box any more; each one has a small folder icon after the expanding arrow (the current folder is shown in the accent colour).
-1. Main screen cover art: the Folder and File cover pictures are 25% larger (130 px to 162 px). The two cover frames fill their column exactly, so the right frame sits a fixed small margin from the window edge, and the row sits a little lower.
-1. Tag Editor Art box: the box is square and the picture keeps its proportions and fills the box, so it shows larger instead of small in a wide box.
-1. Not re-decompiled this pass: these are layout changes only; mechanics.json values are unchanged.

0. The Dark theme is a bit darker (backgrounds, panels, dialog and widget greys lowered). A new "Green Night" theme (black and dark grey surfaces, green accent, white and grey text) is the sixth entry in View > Theme. Screenshot knob: TAGRENAME_THEME=5 picks it.
1. The whole interface is drawn at 80% of its normal size: fonts, spacing and panels all shrink by 20% (theme.rs, UI_ZOOM = 0.8).
2. View > Theme offers five palettes: Dark (default), White, Midnight, Sepia and High Contrast. The choice applies at once. Every colour now comes from the active palette in theme.rs.
3. Screenshot-only knob: TAGRENAME_THEME=<index> picks a palette for a check (0 Dark, 1 White, 2 Midnight, 3 Sepia, 4 High Contrast).


1. Tag Editor (single and multi-file): empty fields are blank. The grey "unchanged" hint is gone from every field, and the "e.g. 5/12" hint is gone from Track # and Disc #. The multi-file help line now says "Unchecked fields of tag are left as they are."
2. Speed: cover art is shared instead of copied, so the cover panels and the Tag Editor no longer copy whole pictures on every frame.
3. Speed: the file list sorts with precomputed keys instead of rebuilding them for every comparison.
4. Speed: debug builds use optimisation level 1; release builds use level 3.
5. Not done yet: opening a large folder still reads every tag and cover on the window thread, so very big folders can pause while loading. Moving that to a background thread is the next step.
6. Not re-checked this pass: the function-level notes in MECHANICS.md were not re-decompiled (the decompiler tools were not available in this session).

# What the earlier pass fixed

1. The folder tree keeps the width you drag it to, also after adding a root folder. The divider is a drag handle on its right edge.
2. The Tag Editor stays attached to the bottom of the window (just above the status bar) when the window is resized.
3. The Folder cover art box finds Folder.jpg / Folder.png in any letter case, and follows the album row you select in the list.
4. In the multi-file Tag Editor, each field and the Art box has a tick box, all off by default. Save writes only the ticked fields.
5. Verification knobs (screenshot mode only): TAGRENAME_MULTI=1 opens the multi-file editor with three rows checked.

## Round: text size, Mask Editor, name previews (2026-11-23)

- Text: the 80% interface zoom is gone (`theme::UI_ZOOM` = 1.0) and every
  font size was raised; the variables legend was 8.5–9.5 pt and is now 13 pt.
- Covers column is 300 pt wide and capped in `cover_panels`, so both cover
  boxes fit at the default window size.
- Mask Editor: the window was opened with a close flag that hid it at once.
  It now opens with the variables, saved masks (session only), a live result
  example and OK / Cancel (Cancel and the window cross restore the mask).
  Variable labels read like the original's, e.g. "Artist (%1)".
- Result preview (Rename tab, Rename preview dialog) and File name preview
  (Get Tags tab, its preview dialog) show the whole new name with the file's
  extension, using the focused file, else the first checked file, else the
  first file. Without files they show the mask with names, e.g.
  "<Artist> - <Title>.mp3".
- Screenshot knob: TAGRENAME_MASK=0|1 opens the Mask Editor for a picture.
- Open: the Mask Editor's saved masks are not saved to disk yet.

## Round: folder tree defaults and removable roots (2026-11-25)

- Linux tree defaults are now just `/` and the home folder; `~/Music` is no
  longer added unless the person adds it as a location.
- A manually added root can be removed by right-clicking it and choosing
  "Remove from tree"; default roots and built-in places do not offer this.
- Right-clicking folder-tree rows and file-list rows no longer offers
  "Open with".

## Round: shell "Open with Tag:Rename" (2026-11-25)

- The Windows installer now registers a per-user "Open with Tag:Rename"
  verb for folders and 22 music extensions, including .spx, .aifc and .mp+.
- The Linux desktop entry advertises the same action to file managers for
  music files and folders.
- Launching the app with a file path loads that file's whole folder and
  checks/scrolls to the file, so the rest of the folder stays visible.

## Round: Windows Media Audio support (2026-11-30)

- WMA, ASF and WMV files now appear in the folder scanner and read their
  tags through a native ASF header parser (Lofty cannot read ASF).
- Title, artist, album, year, genre, track/disc numbers and the other Tag
  Editor fields map from ASF Content Description, Extended Content and
  Metadata Library attributes.
- Checked tag fields save back into ASF attributes; a Content Description
  object is added when a file does not already have one. Remove Tags clears
  the supported ASF metadata objects.
- Verified on real WMA Pro and WMA v2 samples that reading, saving and
  playback metadata stay intact.
- Version bumped to 1.1.9 for both Linux and Windows packages.

## Round: fix saves failing on MP3s with >1 KiB of padding after the tag (2026-12-04)

- Reported: Tag:Rename could not write tags to the MP3s in
  `/mnt/pool/Music/Music/Adam Johnson/Chigliak` ("Error while working with
  music file"), while MusicBrainz Picard writes them fine.
- Root cause: those files (written by Picard) carry ~1.2 KiB of zero
  padding between the ID3v2 tag and the first MPEG audio frame. On every
  save lofty re-detects the file format from the file content and only
  searches the default `max_junk_bytes` (1024) bytes for the first frame
  sync, so the save failed with "no format could be determined from the
  provided file". Reading kept working because the file type is taken from
  the ".mp3" extension, so the tracks loaded fine and only saving broke.
- Fix: every save path (`save_fields`, `write_id3v2_track_text`,
  `write_id3v2_user_text`, `remove_tags`, cover replace/remove) now uses a
  shared `write_options()` that raises `max_junk_bytes` to 8 KiB
  (`WriteOptions::new().parse_options(ParseOptions::new().max_junk_bytes(..))`),
  which propagates into lofty's save-time format check. The audio and the
  padding bytes themselves are untouched.
- Regression test `saves_mp3_with_over_1kib_of_padding_after_the_id3_tag`
  builds a Picard-shaped file (tag + 1211 zero bytes + frames) and asserts
  a save round-trips. All 51 tests pass.
- Reproduced with a standalone lofty 0.25 harness first: default
  `WriteOptions::new()` fails on a copy of "02 - Trinity", raised options
  save it successfully.
- Version bumped to 1.1.10 for both Linux and Windows packages.

## Round: Windows 1.1.10 packages built in the VM (2026-12-04)

- The Windows VM (dockurr/QEMU, share Z:\ = /home/steven/Windows) rebuilt the
  1.1.10 sources. The source tree at Z:\tagrename-windows-build was rsynced
  from the repo (Cargo.toml 1.1.10, tag-save fix, installer and PKGBUILD
  bumped) and Z:\rebuild-all.ps1 was bumped to 1.1.10 names.
- Building on the Z: share proved unusable for a full dependency build
  (43 crates in ~100 minutes); the tree is now copied to the VM's local
  C:\trb10 by Z:\cdrive-build.ps1, built there, and the exe plus the zip and
  Inno Setup installer are pushed back to Z:. Z:\cdrive-build.ps1 mirrors the
  source with robocopy /MIR /XD target so the C: dependency cache survives
  between runs.
- The guest's UK keyboard layout turns typed \ into #, " into @ and | into ~,
  so console commands are typed with forward slashes only; Z: was remapped in
  the elevated console with net use (UNC built from [char]92 because of the
  layout) before running the scripts.
- The first C: build finished in 12m 41s of cargo time (the host was heavily
  swapping, which throttled the VM's vCPUs) and produced
  Z:\Tag-Rename-1.1.10-windows-x64.zip and Z:\Tag-Rename-1.1.10-setup.exe
  (Inno Setup "Successful compile").
- Found while verifying the exe: the title bar version string
  (ui_layout.rs) and the About dialog (ui_dialogs.rs) were hardcoded ("1.1.9"
  and a stale "Tag:Rename 1.1.4"). Both now come from
  env!("CARGO_PKG_VERSION"), and package/README.txt plus
  package/README-windows.txt were bumped to 1.1.10. Linux tests 51/51, Linux
  package rebuilt and reinstalled (~/.local/bin/tagrename
  c9ce6ac81166c96133bc831b9a1e92b9ddf8846d3196ff6b4b1c6c28b4162484), and the
  Linux dist tarball repackaged with the fixed strings.

## Round: tag writes moved off the UI thread (2026-12-04)

- Reported: applying tags froze the app long enough for the desktop to show
  "application not responding". Every tag write path (Tag Editor Save / Save
  and Next / Save and Prev / Remove Tag, the Multi File Tag Editor's Save
  Tags, Paste Tag, the Remove Tags confirmation) looped over the files on
  the UI thread, doing the write plus a full re-read per file — seconds per
  file on a busy disk, all inside the egui frame.
- All of those paths now queue per-file write jobs (FileWrite::SaveFields /
  SetCover / RemoveCover / RemoveTags) to a worker thread through
  App::start_save, mirroring the existing background folder scan. The worker
  sends SaveEvent::Reloaded per file (the row is only replaced when the row
  list still holds the same path at that index), plus one Say and one
  joined Warn at the end. App::poll_saving drains the events every frame at
  the same call sites as poll_loading.
- While a save is running the editor's Save / Save and Next / Save and Prev
  buttons are disabled, the Multi editor's Save Tags button is drawn inert,
  and start_save ignores a second command with a "Still saving..." toast so
  two jobs can never race on the same files.
- Linux: cargo test 51/51, rebuilt and reinstalled to ~/.local/bin/tagrename,
  dist tarball repackaged. Windows sources synced; the Windows 1.1.10
  package will be rebuilt once the in-flight VM build finishes (its C: cache
  makes that an app-crate-only rebuild).

- Windows final packages (rebuilt with the background-save fix; the C:
  dependency cache made this an app-crate-only 3m 34s build):
  Z:\Tag-Rename-1.1.10-windows-x64.zip SHA-256
  1b35cf570da3d4d48693c589bed2570bea57f22bd99ff9c013c7a410a41c5c23 and
  Z:\Tag-Rename-1.1.10-setup.exe SHA-256
  62591c7fcec4f653d1648bf04e0be04b69f9f4ae4b2c990ccbc140ed9af7e939. Both
  copied into the repo dist folder. The packaged exe was verified to contain
  "Tag:Rename 1.1.10" and the new background-save strings
  ("Still saving the previous changes...").

## Round: flat scan of a large library (2026-12-04)

- Reported: opening /mnt/pool/Music/Music (mergerfs FUSE pool, 37,058 audio
  files) with Search Subfolders and Flat File Search loaded nothing, or
  seemed frozen. Three compounding causes:
  1. The scan was single-threaded and did 3-4 file passes per MP3 (lofty
     probe, separate ID3v2 re-reads for the raw track number and the year,
     plus a further lofty MpegFile pass for the MusicBrainz TXXX frames).
     At ~50-100 ms/file that is 40-70 minutes for the library.
  2. Nothing ever sent LoadEvent::Progress, so the "Reading: N files"
     indicator stayed at 0 the whole time.
  3. Every scanned row kept its embedded cover art bytes in memory —
     37,000 covers of 100-500 KB each is gigabytes of RAM on a host that
     was already swapping.
- Fixes:
  - data.rs: the three ID3v2 re-reads are now one pass
    (id3v2_read_extras collects the raw TRCK text, the TDRC/TYER year and
    the TXXX description/value pairs, with UTF-8/UTF-16/UTF-16BE handling
    verified by new tests). read_file_opts(path, keep_cover) lets a scan
    leave cover bytes out of memory; read_cover loads one on demand.
  - ui.rs: the scans first walk the tree collecting paths (0.6 s for the
    pool), then read tags with a small worker pool (up to 8, walk order
    kept) sending Progress { done, total } every 25 files. The status bar
    shows "Reading: done / total files".
  - Covers are loaded lazily: the cover panel, the tag editor open/Next/Prev
    and the Copy from File Art button call App::ensure_cover for the focused
    row; background save jobs remember whether their row held cover bytes
    (SaveJob.keep_cover) so a large multi-save cannot balloon memory again.
- Verified: 54 tests pass (new: flat scan of a multi-level tree, TXXX
  encodings, MusicBrainz field mapping). Headless screenshot runs against
  the real pool: the Chigliak folder loads all 6 files with the correct
  year/track/catalog/ISRC and the 600x600 JPEG cover through the new lazy
  path. Linux binary rebuilt, reinstalled and the dist tarball repackaged;
  Windows sources synced for the final 1.1.10 build.

- Final Windows 1.1.10 packages (flat-scan round included; the preserved C:
  cache made this an app-crate-only 3m 16s build):
  Z:\Tag-Rename-1.1.10-windows-x64.zip SHA-256
  86e8fc8703d23b2fee57e59f9aba096b96e12d0f506bf50344314e59a3d8eae6 and
  Z:\Tag-Rename-1.1.10-setup.exe SHA-256
  bf47ec6b5eb72f4d14a0dd09887e6fb61eb6a161bf8108b98cf4633801b2696f.
  The zip's Tag-Rename.exe is byte-identical to the freshly built
  Z:\tagrename-windows-build\target\release\tagrename.exe and carries the
  version string and the background-save strings.

## Round: Multi File Tag Editor saves nothing until every field is ticked (2026-12-05)

- Reported: selecting all tracks from an artist folder (several albums with
  different genres), typing "Soul;R&B;Funk;Jazz" into Genre and saving
  answered "Nothing to save. Tick the fields you want to change first (all
  start off)." — on every such group of files.
- Two gaps, both fixed in the Tag Editor's multi mode and in the Multi File
  Tag Editor tab:
  1. A field's edit box was disabled until its tick box was turned on, and
     nothing ever ticked it, so typing did nothing and Save had no values.
     Fields are now always editable, and editing a field ticks it (with the
     xx/yy companion of a Track/Disc pair; TagEditor::auto_tick), like the
     original's multi editor.
  2. Multi mode only wrote fields whose value differed from the focused
     file's — so a group whose focused track already had the target genre
     saved nothing even when ticked. Ticked fields now write their value to
     every selected file regardless of the focused file's value (that is
     the "make them all the same" case); single-file mode keeps the
     changed-only semantics. MusicBrainz Album Status / Release Type /
     Album Release Country ticked in multi mode now also write their
     (possibly unchanged) value.
- Tests: multi save writes a ticked field even when the focused file has
  it; single save still skips unchanged values; auto-tick ticks a Track
  pair's total too. 57 tests pass. Linux rebuilt, reinstalled, tarball
  repackaged; sources synced to the Windows tree.

## Round: library-wide genre repair with beets lastgenre (2026-12-05)

- Goal after the Lidarr tag war: normalize the whole library's genres to the
  user's whitelist (38 approved genres + 309 alias mappings, exported from
  the retired Aurral plugin to
  /home/steven/Documents/genre-whitelist-settings.txt), maximum 4 genres per
  album.
- Tools built:
  - scripts/fill-genre-from-siblings.py: fills empty GENRE tags from an
    album's own tracks (whitelisted, first-seen order, capped), with
    --artist-fallback for albums whose siblings were all stripped (CN's Nu +
    Obscure Research). Saves in the file's own tag version (v2.4 stays 2.4),
    restores mtimes. Reuses normalize-genres.py's whitelist/alias logic.
  - Tidarr beets sweep config (docker/tidarr/config/sweep-{config.yml,
    whitelist.txt,c14n.yaml}): beets lastgenre with count: 4, the user's
    whitelist, a canonical tree generated from their alias mappings
    (children lowercase; find_parents matches candidate.lower() against
    them), force: yes, keep_existing: yes, source: album.
- Lidarr's "All files; keep in sync with MusicBrainz" tag setting was
  identified (via its own AudioTagService debug logs) as the writer that had
  stripped genres from 27 CN tracks and more SAULT/other files, one file per
  ~20-50 s. The user switched it to stop the bleed; the exact replacement
  value chosen by them for the Lidarr setting is their call ("New files" or
  "Never").
- Results: CN back to 109/109 "Electronic;Electro". Whole-library
  sibling-fill: 88 empty tracks filled, 20,329 already whitelisted-clean,
  17 albums with no whitelisted source left untouched (their non-whitelisted
  genres preserved).
- beets lastgenre sweep over 2,395 albums ran but contributed nothing:
  Last.fm rejects beets' bundled shared API key with "Pro Required" on every
  lookup (artist/album/track). Until the user supplies a working Last.fm API
  key (beets hardcodes it in beets/plugins.py LASTFM_KEY - no config option;
  patching inside the tidarr container would be lost on image updates), the
  sweep is keep-existing-only and the guarded write was skipped. The
  throwaway sweep DB (beets-sweep.blb) should be deleted before any retry
  because the sweep emptied 1,419 album genres in it.
- Safety note encoded in the run order: albums where lastgenre resolves to
  nothing end up with an empty genre in the DB, so the final write is
  filtered to non-empty genres only (beet write "^genre::^$"); the
  sibling-fill runs first so every album has a whitelisted genre before
  lastgenre touches the DB.

## Round: multi-value genre frames (2026-12-05)

- foobar2000's Album list showed combined entries such as
  "Ambient;Techno (2)" because the normalisation pipeline (normalize-genres,
  the sibling-fill script and Tag:Rename's lofty save) wrote GENRE as ONE
  semicolon-joined string, while foobar splits only proper ID3v2.4
  multi-value frames. A six-file test matrix
  (/home/steven/genre-format-test) confirmed foobar splits a null-separated
  multi-value TCON frame and displays it as "Alpha, Beta" in Properties,
  and does NOT split ";", "//", "/" or "; " inside a single value (also
  disproving a "//" divider theory).
- Tag:Rename's reader was losing multi-value genres entirely: lofty's
  genre() returns only the FIRST value of a multi-value TCON frame (and the
  last frame for duplicate TCONs) - the same files Lidarr rewrote displayed
  just their first genre in the app.
- Fixes:
  - data.rs id3v2_read_extras now also collects every TCON value
    (id3v2_text_values decodes null-separated UTF-8/Latin-1 and UTF-16
    values, deduped across duplicate frames); read_file joins them with ";"
    so the app shows "Alpha;Beta" for a multi-value file.
  - save_fields for MP3s with Genre ticked now rewrites TCON as a proper
    multi-value frame (write_id3v2_genre_values: values null-separated with
    a trailing terminator; ID3v2.3 files keep one joined value; ID3v2.4
    version preserved).
  - normalize-genres.py and fill-genre-from-siblings.py write the values
    list (multi-value for v2.4, joined for v2.3), and normalize-genres caps
    the list at --max (default 4, applied before the change detection).
- Tests: 61 pass (new: multi-value genre read joins values; save writes the
  null-separated frame body verified at byte level). Linux binary rebuilt,
  reinstalled, tarball repackaged; Windows sources synced.

## Round: whole-library genre normalization (2026-12-05)

- normalize-genres.py (dry-run then --apply) over the whole library:
  20,900 audio files scanned, 3,200 rewritten through the whitelist/alias
  logic (unapproved genres dropped - New Wave, Psychedelic variants, Beat
  Music, Merseybeat - casing fixed, capped at 4; 2,696 of them end with
  exactly 4). Nothing was cleared: files whose genres resolve to nothing
  are skipped (--empty keep). A verification dry-run afterwards confirmed
  idempotency.
- New scripts/split-joined-genres.py: converts the remaining single
  semicolon-joined GENRE strings into proper multi-value frames (v2.4
  TCON list, FLAC/MP4 value lists; v2.3 skipped). 9,034 files converted;
  11,744 were already multi-value; CN is 109/109 multi-value at
  "Electronic;Electro". Library genre distribution after: Electronic
  12.8k, Rock 3.0k, IDM 2.6k, Ambient 2.0k, Techno 2.0k, Electro 1.9k ...
  all whitelisted names.
- normalize-genres.py also saves in the file's own tag version (no more
  forced v2.3 downgrade) and gained --max (default 4) applied before the
  change detection.
- Post-Last.fm pipeline decision: beets lastgenre is retired (Last.fm API
  now requires a Pro subscription; beets' bundled key is rejected on every
  lookup and there is no override). Genre authority going forward is
  normalize-genres.py (existing tags through whitelist/aliases) +
  fill-genre-from-siblings.py (empty tags from album/artist) +
  split-joined-genres.py (layout), all using
  /home/steven/Documents/genres.txt. The throwaway beets sweep DB
  (beets-sweep.blb) was deleted; the lastgenre sweep configs remain in
  docker/tidarr/config/ for reference.

## Round: album-row aggregates refresh after background saves (2026-12-05)

- Reported alongside the multi-value work: applying a genre to a selected
  artist folder left the file list LOOKING unchanged - the Genre column was
  clipped at the panel edge ("Electronic" read as "Electroni") and the
  album (folder) rows kept their pre-save aggregate values ("Ambient",
  "Electro;Electronic") while the underlying files were correct.
- Verified the artist-folder multi-edit applied to all 196 files across
  three pool disks (MP3s on disk1, FLACs on disk4/disk5 through mergerfs).
- Fix: the save worker now re-reads the album row for each affected folder
  (read_folder_row, off the UI thread) after the per-file jobs and sends it
  as SaveEvent::FolderRow; poll_saving replaces the matching folder row.
  Multi-file saves de-duplicate the folders, so a 196-file save refreshes
  each album row once.
- Test: background_save_refreshes_album_row_aggregate - a save onto one
  track of an album updates the album row's aggregate genre. 62 tests pass.
  Linux binary rebuilt, reinstalled, tarball repackaged; Windows sources
  synced.

## Round: 1.1.11 and the Genre column layout (2026-12-05)

- The multi-save/multi-value fixes were installed while the user's app
  instance kept running, so the running binary predated them and the multi
  editor still answered "Nothing to save" until a restart picked the new
  build up. Version bumped to 1.1.11 so the title bar shows which build is
  running.
- The Genre column showed clipped values ("Electroni", "Technn"): the saved
  column layout had the Genre column dragged to 900 px, pushing it past the
  panel edge. ~/.config/tagrename/columns.txt reset to 170 px.
- 62 tests pass; Linux binary reinstalled after the app was closed, tarball
  repackaged, Windows sources synced.

## Round: tick-gated editing restored in the group editors (2026-12-05)

- User preference after using the always-editable multi editor: the group
  tag editor and the Multi File Tag Editor tab must keep fields DISABLED
  until their tick box is on (the original's behaviour). The always-
  editable change from the multi-save round was reverted; auto_tick stays
  as a safety net (inert while fields are gated) and the multi-save
  semantics from the same round remain: a TICKED field writes its value to
  every selected file even when the focused file already has it.
- 62 tests pass; binary reinstalled, tarball repackaged, Windows sources
  synced.

## Round: UTF-16 genre truncation in the raw TCON reader (2026-12-05)

- Reported: the Underground Resistance "Interstellar Fugitives" album
  (ID3v2.3, UTF-16 tags) displayed its genre as "Technn" in Tag:Rename
  while the stored value is "Techno". Headless screenshot reproduced it.
- Root cause in id3v2_text_values: the UTF-16 value splitter scanned for
  two consecutive ZERO BYTES, but in UTF-16LE the last character's low
  byte is 00 and the terminator starts with 00 - the scan matched the o's
  own low byte plus the terminator, cut the segment mid-character, and
  chunks_exact then dropped the orphan byte: "Techno" read as "Techn".
  Every UTF-16 genre read through the raw frame reader lost its last
  character this way.
- Fix: split on zero 16-bit UNITS (chunks_exact(2)), not zero bytes.
  Tests added: the exact UR frame body, a two-value UTF-16 frame
  ("Techno"/"House"), and a trailing-space value (the space belongs to
  the value; only the zero unit terminates). The probe now reads
  genre="Techno" for the UR file. 65 tests pass; binary reinstalled,
  tarball repackaged, Windows sources synced.

## Round: case-insensitive folder tree ordering (2026-12-06)

- Reported: the folder tree sorted artist folders byte-wise, so lowercase
  names ("april june", "berlioz", "syr.electric") grouped after every
  uppercase name, following "_-Ziq".
- tree_children, jump_tree_letter's roots and the tree panel's root list
  now sort by the lowercased file name, so lowercase artists sit at their
  alphabetical letter. The file list already sorted case-insensitively.
- 65 tests pass; binary reinstalled, tarball repackaged, Windows sources
  synced.

## Round: right-aligned scrollbars and the Subfolders column (2026-12-06)

- The scroll bars sat inside a reserved gutter (egui's non-floating scroll
  style plus the panel's inner margin), leaving a gap at the panel edge.
  The theme now sets spacing.scroll.floating = true with zero content and
  outer margins, so scroll bars float fully right-aligned over the content
  edge (folders panel, main list, every scroll area).
- New "Subfolders" column (last position, id 12): folder rows show how
  many direct subfolders they contain (albums under an artist), file rows
  show 0. MusicFile carries subfolder_count, read_folder_row counts the
  direct subdirectories while scanning, the sort key is the zero-padded
  count (click the header twice for "most subfolders first"), and the
  filter dropdown gained "Subfolders". Existing saved column layouts keep
  their widths; the new column appears automatically.
- 66 tests pass (new: folder_row_counts_direct_subfolders). Linux binary
  reinstalled, tarball repackaged, Windows sources synced.

## Round: crash fix for the Subfolders column (2026-12-06)

- Reported: the app crashed as soon as Search Subfolders was enabled.
  Reproduced headlessly (TAGRENAME_SEARCH_SUBFOLDERS=1 preset plus a launch
  path): the row renderer builds a fixed cells array per row and the new
  Subfolders column made the column table 13 wide while the cells array
  stayed 12 - the first row render indexed out of bounds.
- Fix: the cells array gained the 13th entry (folder rows show their
  direct subfolder count when > 0; file rows and childless folders stay
  blank). A scan_folder_rows_pub wrapper was added for the env-gated crash
  repro test (TAGRENAME_SCAN_TEST=<root> cargo test scan_repro_sub).
- Verified headlessly: the Search Subfolders flow over the real library
  loads 1,062 folder rows and runs clean. 67 tests pass; binary
  reinstalled, tarball repackaged, Windows sources synced.

## Round: background folder expansion (2026-12-06)

- Reported: "Application Not Responding" when expanding folders with many
  subfolders, plus apparent crashes and a folder showing as expanded
  without its rows appearing. Expanding an artist folder ran
  read_child_rows on the UI thread (90 album subfolders = tens of seconds
  of tag reads), and rebuild_rows_from_folder re-walked the whole loaded
  library on every expand/collapse. The "crashes" were the frozen app
  being killed.
- Fixes:
  - Expansion is asynchronous: toggle_row_expand spawns a worker that
    reads the child rows and sends them back; App.expanding tracks the
    running expansion, poll_expanding applies it (called alongside
    poll_loading/poll_saving), and toggle ignores a click for a folder
    that is already expanding. The freeze and the kills are gone.
  - rebuild_rows_from_folder reuses the loaded folder's cached one-level
    rows (App.root_children, set at finish_load) instead of re-walking
    the library on every toggle.
  - load_folder drops a running expansion so rows cannot land in a new
    list.
- Double-click on the folder icon or name already toggled expansion (the
  row's response covers the whole row); with the freeze gone it now feels
  instant.
- Tests: settle() and the expansion tests wait via poll_expanding. 67
  tests pass; binary reinstalled, tarball repackaged, Windows sources
  synced.

## Round: expanded children hug their parent in sorted views (2026-12-07)

- Reported: folders "not expanding" when the list was sorted by Subfolders
  (descending). The expansion actually ran - the rebuild then re-sorted
  the rows and the new album rows (subfolder count 0) landed at the bottom
  of the list, away from their parent folder.
- visible_rows now keeps expanded folders' children directly beneath the
  parent row after a sort (hug_expanded_children: a depth-first pass over
  the sorted rows emitting each expanded folder's stored children right
  after it). The sort still decides the folder order; expanding one
  folder does not disturb the rest of the list.
- Test: sorted_view_keeps_expanded_children_next_to_their_folder sorts by
  Subfolders descending, expands an album, and asserts the artist, album
  and file rows stay adjacent in order. 68 tests pass; binary reinstalled,
  tarball repackaged, Windows sources synced.

## Round: bounded cover-texture cache and the Album Artist column (2026-12-06)

- Reported: crashes when double-clicking folders (even to collapse them).
  No panic or coredump in the journal, but one app instance peaked at
  2.8 GB of memory: the cover-texture cache (HashMap<String,
  TextureHandle>) keyed by the cover Arc's address grew without bound -
  every focused file loaded its cover as a new GPU texture and nothing
  was ever evicted. Long browsing sessions hit the OOM killer, which
  kills without a panic - matching the silent crashes.
- Fix: the texture cache is bounded - each entry carries its last-use
  time; when the cache outgrows 24 textures, least-recently-used entries
  (older than 120 s) are evicted. Covers re-decode from disk on demand
  (ensure_cover/read_cover), so eviction is invisible beyond one
  re-decode.
- New "Album Artist" column (id 13, after Subfolders; appending keeps
  saved column widths aligned): folder rows aggregate album artists, file
  rows show their album artist. Sortable (SortColumn::AlbumArtist) and in
  the Filter by dropdown and View > Columns menu.
- 68 tests pass; binary reinstalled, tarball repackaged, Windows sources
  synced.

## Round: Album Artist column alignment fix (2026-12-06)

- Reported: after adding the Album Artist column, every column showed the
  next column's value (Track # showed years, Genre showed track numbers,
  Album Artist showed the subfolder count) and the track rows lost their
  album artist. The row renderer's cells array had the album artist
  inserted at position 1 while the column ids stayed in place - the whole
  row was off by one from the Album Artist column onward.
- Fix: the cells array is now strictly in COLS id order (album artist
  last, id 13), so every column shows its own value. Folder rows
  aggregate the album artists of their tracks (join_limited, like the
  Artist column) instead of showing nothing.
- 68 tests pass; binary reinstalled, tarball repackaged, Windows sources
  synced.

## Round: folder rows show common tags (the original's folder view) (2026-12-07)

- Requested with a screenshot of the original: folder rows display a
  field's value only when EVERY track beneath them shares it - an artist
  whose albums all carry the same genre shows that genre at the artist
  level; differing values leave the field blank. Tag:Rename previously
  showed "value1, value2…" join_limited lists.
- read_folder_row now aggregates with common-value semantics per field
  (artist, album_artist, album, year, genre): values noted into a
  common/uniform map, uniform fields written, differing fields blank.
- The expansion worker re-aggregates the expanded folder's own row from
  its children (data::aggregate_folder_row, reusable), so expanding an
  artist whose albums agree fills the artist-level values. A child folder
  row with a blank field (its own tracks disagreed) makes the parent's
  field blank too.
- Post-save refreshes propagate upward: after an album's FolderRow event,
  the parent (artist) row is re-aggregated from the in-memory children
  when expanded.
- Tests: uniform genres show at the folder level; differing genres blank;
  (join_limited kept for the tag-kind column). 70 tests pass; binary
  reinstalled, tarball repackaged, Windows sources synced.

## Round: duplicate folder rows in the subtree scan (2026-12-07)

- Reported: folders "aren't expanding" after the whole-tree scan change.
  Root cause: the subtree walk pushed the loaded folder itself into the
  folders list (walkdir yields the start entry), so the folders list held
  the root twice; the bottom-up folder-row build then ran the root twice
  and its children list gained a duplicate of its own folder row - every
  folder row appeared twice and expansion looked broken.
- Fix: dedupe the folders list after the walk.
- 70 tests pass (the env-gated TAGRENAME_SCAN_DEBUG print added for scan
  debugging); binary reinstalled, tarball repackaged, Windows sources
  synced.

## Round: crash logging, empty-folder delete, fresh folder rows, cover panel alignment, columns menu (2026-12-07)

- Crashes on open/close of folders left no trace: no panic text in the
  journal, no coredumps, no OOM kills. Added crash capture: main()
  installs a panic hook writing the message, location, thread and
  backtrace to ~/.local/share/tagrename/crash.log (RUST_BACKTRACE
  enabled at startup), and the new ~/.local/bin/tagrename-run wrapper
  (the .desktop Exec) logs any non-zero exit status to the same file, so
  a native crash also leaves evidence. The data-path expand/collapse
  repro against the real library passed without panic.
- Deleting an empty folder did nothing: delete_files only removed files.
  Folder rows now delete when the directory is empty (the original's
  behaviour); anything not empty or locked stays and is reported. The
  confirmation dialog words items accordingly, and deleted rows are
  purged from the scan's caches.
- Folder rows could revert after a tag save: rebuild_rows_from_folder
  read the load-time root_children snapshot, so a collapse re-showed
  pre-save values. The scan's per-folder children cache (kept current by
  the save refresh) is now the single source of truth for rebuilds;
  root_children removed.
- Cover panels: heights now match the tag actions column, title and
  picture dimensions share one line, buttons pin to the panel bottom,
  and the leading padding is gone - both boxes and the tag actions end
  on one straight line and the main view shifts up. The art sits
  centred, never wider than the panel.
- The Options > Columns menu lists columns alphabetically; the
  persisted layout order is untouched.
- Scan pause at the same count explained: the walk order is
  deterministic and a few slow-to-read MP3s (Metro Area's "Miura" reads
  in ~2.3 s) sit at the same position, so the same worker stalls at the
  same count. No bug.
- 71 tests pass; binary reinstalled, tarball repackaged, Windows sources
  synced.

## Round: scan no longer freezes on a wedged file; drive issue diagnosed (2026-12-07)

- Reported: the subfolder scan sticks at 20450/20901 again, currently
  stuck; scanning the Metro Area folder directly is quick.
- Caught it live: a scan thread sat in FUSE request_wait_answer on one
  open fd — /mnt/pool/.../Phaeleh/Afterglo 0.01 [2010]/13 - Phaeleh -
  Fuzzbox.mp3 (a 107 MB mix, the largest file in the library, so the
  most read requests of any single file). mergerfs's FUSE queue had
  waiting=0 and two mergerfs threads were in D state; /sys/block/sdc
  (disk1, the 18TB drive) showed 1 I/O in flight churning 4.25 s of
  io_ticks per 5 s wall for 30+ minutes — the drive is stuck in an
  endless internal read-retry loop on a region of that file while all
  other reads pass. Nothing on Linux times such a request out.
  Metadata and repeated whole-file reads (even cache-evicted, direct)
  succeed afterwards, so the file and the pool are fine on retry; the
  drive is the suspect. SMART check recommended:
  sudo smartctl -a /dev/sdc
- App fix: read_rows_parallel reworked. Workers pull from a shared
  queue (an atomic index) into shared slots and are detached, not
  joined; a wedged worker now blocks only its own file. A waiter
  detects stalls: after 20 s the progress line names the file
  ("disk not responding: <name>"), after 90 s the wedged reads are
  abandoned, the scan finishes, and finish_load warns with the file
  names and a SMART suggestion. Done and Progress events carry the
  unreadable/stuck info.
- Tests pass; release built; tarball repackaged; Windows sources
  synced. The old background installer installs the new binary when
  the running app closes.

## Round: flat/folder view switches no longer rescan (2026-12-07)

- Reported: with the full 20,901-file library scanned in subfolder
  view, ticking Flat File Search started a complete rescan; unticking
  did not stop the running scan and forced another rescan.
- The scan's per-folder children cache is now the single source for
  both list views: after a Flat File scan the folder tree is derived
  from the file rows (grouped by parent, folder rows aggregated
  bottom-up - derive_tree_cache), and the flat list is collected from
  the cache. cache_folder/cache_full track what the cache covers.
- Ticks and focus are remapped by path across swaps; a running scan is
  abandoned when a toggle is flipped (dropping it stops its workers),
  and Refresh (Ctrl+R) still genuinely rescans.
- The Search Subfolders toggle uses the same rules: unticking is always
  instant (the cache top level is the one-level view), ticking is
  instant when the cache already covers the subtree.
- Caveat noted in the code: a tree derived from a flat scan cannot
  include folders with no music beneath them (a flat scan never visits
  them); a folder scan populates those normally.
- 73 tests pass (two new: instant flat/tree swap without a scan; a
  running scan stopped by unticking); binary installed, tarball
  repackaged, Windows sources synced.

## Round: folder deletion like a file manager (2026-12-07)

- Reported: unable to delete folders, e.g. /mnt/pool/Music/Music/Human
  League, with "folder not empty or file locked", while the file
  manager deletes it fine. The folder was empty of music but held
  Lidarr/Aurral metadata leftovers (artist.nfo, folder.jpg,
  clearlogo.png) — the empty-folder-only check refused it.
- Folder rows now delete recursively (remove_dir_all), like a file
  manager: music files, artwork and .nfo leftovers all go. The delete
  confirmation dialog states this explicitly and is the guard.
- After deletion, every folder row above the deleted one re-aggregates
  (track counts, subfolder counts, common values) through the scan's
  cache, and all cache entries beneath a deleted folder are purged.
- Failure wording updated (permission / file in use).
- 74 tests pass (new: deleting a folder row removes its contents);
  tarball repackaged, Windows sources synced; binary installed on app
  close.

## Round: extra delete confirmation for folders containing music (2026-12-07)

- Requested: the recursive folder delete deserved a second prompt when
  music is actually inside.
- Flow: the first Yes scans the selected folders for music files. A
  folder holding only artwork/.nfo leftovers (the Human League case)
  deletes straight away; if the selection contains music, a second
  window lists each folder with its file count ("Human League — 0" is
  skipped; only music-holding folders appear) and asks "Yes, delete
  them too" / "No".
- music_counts helper at module level (a stray #[cfg(test)] from the
  move briefly made it test-only and broke the release build; caught
  by the release compile).
- 75 tests pass (new: only music-holding folders are listed); tarball
  repackaged, Windows sources synced; binary installed on app close.

## Round: saves could write to (and display under) the wrong release (2026-12-07)

- Reported: after writing tags, tracks showed under another artist
  (Riohv's files under the Quiroga node), an album's tracks sometimes
  doubled (10 shown as 20), and a later save overwrote the earlier
  release's tags. Disk verified: the files were in their right folders;
  the row list was lying.
- Root cause class: saves were tied to ROW INDICES captured when the
  editor opened. The row list rebuilds while an editor sits open
  (folders expanded/collapsed, a previous save's events still applying),
  and a stale index then points at another row: the write goes to that
  row's file (the overwrite), and the re-read row values get written
  into the cache under the wrong album (the display corruption).
- Fixes:
  - The tag editor now captures the edited files by PATH at open
    (TagEditor.paths); save_current emits them; apply_result resolves
    each path to its current row and builds the write from that row's
    fields. A vanished file is skipped, never substituted.
  - SaveEvent::Reloaded drops its index: the re-read row is matched by
    path in the visible list (and in the scan's cache), so no stale
    index can put values on the wrong album.
  - Renames (files and folders) now remap every path-keyed cache (scan
    children rows and keys, expansion rows, the left tree's memo), so
    re-aggregations cannot resurrect old names.
  - Self-healing: the rebuild dedupes rows by path, and when a save
    batch finishes, the row list is checked for duplicates and repaired
    from the cache (view-aware) if any appeared.
- Tests (77 total): a full flow - scan, expand, save, collapse,
  re-expand, save another artist - asserts unique rows, correct
  placement, and that each write landed on the right file; and the
  exact reported scenario: editor open, list shifts, save follows the
  edited file and does not leak the tag to the shifted-in row.
- Binary installed, tarball repackaged, Windows sources synced.

## Round: edits while a save streams queue up and apply in order (2026-12-07)

- Follow-up to the stale-index fix: the user had also seen edits made
  while a save was streaming replace the tags of the tracks being
  saved - same stale-index mechanism, now eliminated by path-targeted
  writes. But a second save while one ran was refused outright
  ("Still saving the previous changes...").
- start_save now queues the batch (PendingSave queue) instead of
  refusing; poll_saving starts the next queued batch when the running
  one finishes (in order, skipping empty batches so the queue cannot
  stall). The status line says what is queued.
- 78 tests pass (new: two saves started back-to-back - the first runs,
  the second queues, both land on their own files); binary installed,
  tarball repackaged, Windows sources synced.

## Round: the tag misdirect explained and fixed; incremental filter (2026-12-07)

- Second misdirect report (Teel's genre landed on Tara Clerkin Trio's
  tracks), and the follow-up screenshot showed an album's tracks
  duplicated while filtering. Together they exposed the real
  mechanism: Edit Selected Tags on a ticked FOLDER row gathers every
  file beneath it (walkdir) and APPENDS those rows to the visible
  list, ticked - and they stayed there after the editor closed. Every
  later multi-edit silently included the leftovers: the doubling
  (10 -> 20) and tags written onto a previous release's tracks.
- Fix: the gathered rows are tracked by path (gathered_paths) and
  removed - with their ticks - when the tag editor closes
  (close_tag_editor_gather, hooked at the dialog's close point). The
  tracker resets wherever the list is rebuilt (rebuild, load, view
  swaps), since those drop the appended rows anyway.
- Defence in depth: a finished save batch now clears the ticks (the
  edit consumed the selection), so no leftover selection can join a
  later operation.
- Filter: a bare word (no * or ?) now matches anywhere in the value
  (contains), so "tara clerkin tri" finds Tara Clerkin Trio while
  typing; explicit wildcards keep the PathMatchSpec semantics.
- 79 tests pass (new: gathered rows and their ticks leave with the
  editor, and a later session gathers only its own folder's files);
  binary installed, tarball repackaged, Windows sources synced.

## Round: the status bar explains itself (2026-12-07)

- Asked: what does "Mode: All" mean, and why does it never change?
- It is the tag-type filter inherited from the original's status bar
  (Options -> Mode: All / ID3v2 / WMA / Ogg-Flac / Mp4-M4a / APEv2);
  the list shows only files with that tag kind. It never changed
  because the menu was never opened.
- The status-bar label is now clickable (cycles the modes, tooltip
  explains it) and the active text filter is shown next to it in accent
  colour ("Filter: Artist = tara clerkin trio") while it is on - an
  empty filtered list no longer looks like a mystery.
- 79 tests pass; binary built (installed on app close); tarball
  repackaged, Windows sources synced.

## Round: editor shows the file path; the gather no longer touches the list (2026-12-07)

- Requested: the tag editor's File box shows only the file name; the
  full path is handy for knowing where the track is.
- The File box now shows the full path in single-file mode; multi and
  gathered selections show their common folder with the file count
  ("…/Tides [2013] — 11 files"). The window title keeps the file name.
- Also completed the gather redesign this round started: Edit Selected
  Tags on a ticked folder now passes the gathered files to the editor
  as direct targets (TagEditor::open_gathered) and never appends them
  to the visible list - the duplication the user reproduced (expanding
  Tides, opening the editor on the folder) is gone by construction.
  apply_result reads the current fields of gathered files from disk;
  gathered sessions hide Save and Prev/Next (per-list navigation does
  not apply) and Remove Tag removes the tags of every gathered file.
  The close-time cleanup machinery (gathered_paths) was removed with
  it. (A too-wide cleanup cut briefly removed a large block of ui.rs;
  restored from git and re-applied surgically.)
- 79 tests pass (gather test rewritten: the list gains nothing, the
  folder tick is consumed, and a later session targets only its own
  folder's files); binary installed, tarball repackaged, Windows
  sources synced.

## Round: column sorts keep tracks inside their albums (2026-12-08)

- Reported: after genre edits in Various Artists, sorting by File Name
  put every track outside its album folder (all tracks flat at the top
  in name order, album rows below childless); sorting by Genre looked
  correct again.
- Cause: the sort orders every row globally, and file names (digits)
  sort before album names (letters) - so the tree-hug walk met the
  tracks first, emitted them standalone, and found them "already used"
  when it later reached their album row.
- Fix: hug_expanded_children now claims the descendants of every
  expanded folder that is itself in the list up front; the walk then
  emits only unclaimed rows, so a folder's children always appear
  beneath it no matter where the sort puts them, and children follow
  the active sort's order within their folder. A safety net emits any
  claimed row whose folder never appeared.
- 80 tests pass (new: with a File Name sort the list starts with
  artist/album rows and every album keeps its three tracks beneath it);
  binary installed, tarball repackaged, Windows sources synced.

## Round: the collapse crash found and fixed (2026-12-08)

- Reported: the app crashes when randomly closing albums from an
  expanded view (repeatable by expanding/collapsing in Search
  Subfolders view; tends to happen on collapse).
- The crash logger earned its keep: crash.log held two panics -
  "index out of bounds" at src/ui_layout.rs:1282 (len 1100 / index
  1102, and 181 / 198), main thread, both on collapse.
- Cause: the expand/collapse click handlers ran INSIDE the row-paint
  pass. A collapse rebuilds the row list (self.files shrinks) while
  the same frame's paint loop keeps indexing with indices captured
  before it - out of bounds as soon as enough rows followed the
  clicked one on screen. That is also why it was random: it needed a
  collapse with many rows still to paint after it.
- Fix: the click now queues the toggle by path
  (pending_row_toggle / queue_row_toggle); the row list is untouched
  for the rest of the frame, and apply_pending_row_toggle runs right
  after the paint loop (before the next frame's visible-order
  computation). Plus a bounds guard in the paint loop as defence in
  depth.
- 81 tests pass (new: a queued toggle changes nothing until applied);
  binary installed, tarball repackaged, Windows sources synced.

## Round: genre layout confirmed and completed across formats (2026-12-08)

- Question: what layout was chosen so genres align with foobar2000?
  From the earlier six-variant experiment, the landed convention is:
  semicolon-joined without spaces everywhere in the UI ("Alpha;Beta");
  MP3/ID3v2.4 = ONE TCON frame with the values null-separated inside it
  (the standards-correct multi-value form, variant 01); ID3v2.3 = one
  ";"-joined value (variant 02). Rejected: "//", "; " with space, two
  separate TCON frames, and mutagen's "/" join on v2.3.
- Verified on disk with the app's own save path (env-gated probe test
  over t.flac / t.mp3 / t.m4a). Found and closed a divergence: the app
  wrote FLAC/OGG/MP4 genres as ONE semicolon-joined line while the
  genre pipeline (normalize-genres.py) and foobar2000 write one value
  per GENRE line / per ©gen item - and the app's read kept only the
  FIRST of several lines. Now: save writes one item per value for
  Flac/Opus/Vorbis/Speex/Mp4 (push, not insert - insert replaces
  same-key items), and the read joins every genre value with ";".
  Verified: FLAC on disk ['Synth Pop','Dream Pop','Downtempo'], MP4
  ©gen the same, MP3 TCON one frame three values; the app reads all
  three formats back as "Synth Pop;Dream Pop;Downtempo".
- 83 tests pass; binary built (installed on app close); tarball
  repackaged, Windows sources synced.

## Round: clearing a tag field saves the blank (2026-12-12)

- Reported: deleting a tag editor field's text did not save the blank;
  the old value stayed. Only changing it to another value was written.
- The editor already queued an emptied field (single mode compares the
  new value with the file's own, multi mode writes ticked fields), so
  the loss was in the writer: Year only wrote a valid number and did
  nothing for "", Disc/DiscTotal turned "" into 0, so the old frames
  survived the save.
- save_fields now removes the date frame when Year is empty, and removes
  the disc number/total frames instead of writing 0. The common text
  fields (Title, Artist, Album, Comment, Genre, Track) already became
  blanks; a new test covers all of them together on an MP3.
- The Tag Editor's shared text-field branch now also auto-ticks in
  multi mode, matching the Comment/Track/Rating branches.
- Tests: 85 pass (new: clearing_common_fields_writes_blanks and
  single_save_writes_an_emptied_field). Binary rebuilt and installed
  (/home/steven/.local/bin/tagrename SHA-256
  d60aec9241940fa5a8e008df8f85f4e675328c0687d84728e7393d0a3714055e);
  dist/tagrename-1.1.11-linux-x86_64.tar.gz repackaged (SHA-256
  aa71c367fe7895f61f13ebaeae5f9d2824a00bcc8e7882992a478d73d3453c99).
  An already-open app keeps the old inode until restarted.

## Round: Save and Prev/Next keeps editing the same field (2026-12-12)

- Requested: after Save and Next, leave the cursor in the field being
  edited on the neighbouring file, with its whole value selected so the
  next keystroke replaces it.
- TagEditor now remembers the last text field that had focus
  (active_field). Save and Prev/Next capture it before move_focus loads
  the neighbouring file and set it as focus_after.
- Each editor text widget has a stable id (field_widget_id). On the next
  frame field_row requests focus for the remembered field before drawing
  it and seeds its TextEditState with CCursorRange::select_all_str, so
  the full value is selected and typing replaces it. Empty fields get
  the cursor with no selection. Rating and Compilation are not text
  boxes, so they are excluded.
- Same behaviour on Save and Prev as well as Save and Next.
- Tests: 86 pass (new:
  moving_to_another_file_refocuses_the_same_field_and_selects_it, which
  drives field_row over two egui frames and checks both the focus and
  the selected range). Binary rebuilt and installed
  (/home/steven/.local/bin/tagrename SHA-256
  f17a6ac47fe0857a13e1d9ce3044e7d26aaba01b818d98a299c25cd2392ec377);
  dist/tagrename-1.1.11-linux-x86_64.tar.gz repackaged (SHA-256
  b238a46d051be9a52fa21abb0974e931e49abc82df332f0fd02993b989f21b69).

## Round: 1.1.12 packages, Windows ZIP and installer (2026-12-12)

- Version bumped to 1.1.12 in Cargo.toml/Cargo.lock, the package
  READMEs, PKGBUILD, package-windows.bat and tagrename-installer.iss.
- Linux: cargo test 86/86; package.sh rebuilt
  dist/tagrename-1.1.12-linux-x86_64.tar.gz (SHA-256
  13705e0127518f3c194948811b15f800e1b8fad826e79e84fdcfc49a5cb917ed)
  and installed /home/steven/.local/bin/tagrename (SHA-256
  3c38869be604c57c3db963bdd77dec97a7d71d921fbcbb2330d60bdaf46eb6bf).
  The binary contains "Tag:Rename 1.1.12".
- Windows: the source tree at Z:\tagrename-windows-build was synced to
  1.1.12 and built in the VM's local C:\trb12 cache with the existing
  Rust toolchain. Inno Setup compiled the installer successfully.
  dist/Tag-Rename-1.1.12-windows-x64.zip (SHA-256
  1074e2eca9bc697a029b4a011326e559c5219f3c1e33b3f6ad2bbba34e2a5af0)
  and dist/Tag-Rename-1.1.12-setup.exe (SHA-256
  8608030a93f5dd0ade5c499d9521ba1794f2653a4d4b2f3a95a56cf12ada252d).
- Installer verified in the VM: copied to C:\trsetup and run silently
  (/VERYSILENT /SUPPRESSMSGBOXES /NORESTART). It installed
  Tag-Rename.exe dated 12/12/2026 12:33 at 17,466,368 bytes (the fresh
  build) and launched the app. The earlier 1.1.8 install was replaced.
- Artifacts copied to dist/; SHA256SUMS.txt now lists the three 1.1.12
  files.


