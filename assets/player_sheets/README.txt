Galebound player sprite sheets
==============================

One folder per body type (masculine, feminine) and outfit (training,
adventurer, fighter, mage). In each:

  character.png   the master sheet: 4 columns x 5 rows of 96x96 frames
                  (384x480), transparent background
  character.json  frame coordinates, timing, loops, pivot, class/weapon
  preview.png     the sheet at 2x with its grid, labels and ground line
  animations/     each row on its own as a 4-frame strip

Rows: 0 idle, 1 light attack, 2 heavy attack, 3 block, 4 jump
(take-off, rising, falling, landing). Attack frames are always
wind-up, hit, follow-through, recovery.

Every frame has the character's feet at (48, 88) in its cell and faces
right; the game mirrors it to face left.

previews/ holds a preview per body type, one per outfit, the full
contact sheet and masculine/feminine side by side.

These files are made by export-spine.bat (export-spine.sh on Linux).
The copy in assets/player_sheets is built into the game; you can paint
over a character.png there (keep it 384x480) and rebuild the game.
See CHARACTERS.md for adding outfits and animations.
