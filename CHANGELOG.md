# Changelog

## Unreleased

## 0.6.0 - 2027-01-02

- Edit with AI works like a retoucher: it can also use curves, single colours, clarity, dark corners, sharpness and noise reduction, reads the photo's tones and colours, looks at its own result and fixes it (up to twice), and can be stopped. Buttons "Brighter", "Warmer", "More natural" and "More like film" adjust from there. If you name a style it may search the web. You are asked to agree again.
- The app is now called MauPhim. Your settings and edits stay as they are.
- Clicking outside a dialog closes it, the same as Esc.
- Find the sharpest also asks Claude: full-resolution cut-outs of each series are sent when you press it, once you have agreed. "Search again" measures the folder afresh and asks Claude about every series again. Claude can clear a "softer" tag or flag a photo that is clearly blurry; the app never marks or moves anything by itself.
- Keep, reject, unmark or trash all the photos you picked at once, with Undo for marks. Delete moves the picked photos (or the open one) to the Trash, and always asks first.
- After finding the sharpest, one button rejects the softer and blurry photos.
- Find the sharpest is about three times faster, and remembers its tags when you reopen a folder; only new or changed photos are looked at again.
- Fixed: a film name was cut mid-word, and the box for naming a look opened out of sight in the smallest window.
- Series are grouped even when the camera moved a little or another shot came in between. A shot that focused on the background (Canon EOS M3) loses to one that focused on the subject.

## 0.5.0 - 2026-12-31

- Move all rejected photos to the Trash in one go. The app always asks first, never deletes for good, and keeps your edits in case you put a photo back.
- RAW photos show at once as you step through a folder, then sharpen into the exact version.
- ⇧P and ⇧X keep or reject a photo and go to the next one.
- Find the sharpest: one button compares similar photos in a folder and looks for blur, on your Mac. Each series gets one "Sharpest"; the others are tagged similar, softer or possibly blurry, and two filters split the folder into photos worth a look and the rest. The app only suggests and never marks or moves a photo by itself.
- RAW photos open with the brightness and colours of the camera's own JPEG, learned on your Mac from the JPEG inside each file. **RAW photos you have not edited yet will look and export differently from before.** Photos you already edited keep their look, and the new "Camera colours" button switches between the two. Older versions of the app refuse RAW edits saved by this one instead of overwriting them.
- Lens correction for the Canon EF-M 15-45mm on the EOS M3, off by default: straightens bent lines, and on RAW photos also evens out dark corners and colour fringes. The app reads what the camera already corrected and leaves that alone. Measurements from Lensfun (CC BY-SA 3.0).
- Text boxes no longer get an outline while you type in them; their own border turns stronger instead. Keyboard focus on buttons and sliders is one thin line, not a thick ring.
- Fixed: the window turned solid blue behind dialogs, and unticked boxes on photos were blue.

## 0.4.1 - 2026-12-29

- Synced `den-vang` Black & Gold design system standard, skills, and unified control corner radius (`8px`) and overlay tokens.

## 0.4.0 - 2026-12-29

- 34 film-inspired looks across six camera makers (Fujifilm, Ricoh GR, Leica, Nikon, Sony and Canon), grouped by maker in the film tray, the macOS menu and AI suggestions.
- Mac `.dmg` installers, a one-line install script and a Homebrew Cask.

## 0.3.2 - 2026-12-28

- A quieter window: no title at the top, and the columns reach the edge.

## 0.3.1 - 2026-12-28

- A simpler layout: five tabs (Colour, Detail, Areas, Spots, Crop; ⌘1 to ⌘5) show one kind of edit at a time, and a dot marks the ones you changed.
- Zoom, original, undo and redo are buttons above the photo, and the export settings sit next to the Export button.
- Zoom smoothly up to 400% at the pointer: pinch on a trackpad, turn the mouse wheel, or hold ⌘ and scroll.
- Smaller, softer buttons without hard outlines.
- Switch between Vietnamese and English with one click, below the photo strip or on the first screen.

## 0.3.0 - 2026-12-28

- Let an area change only one colour: click the sky, and clouds, trees and roofs in the same area stay as they are.
- Click a blemish, dust or a small object to remove it. The spot is filled from a nearby part of the same photo, on your Mac. Click its ring to bring it back.
- Balance light and colour with one button or `A`, and straighten a tilted photo with one button. Both run on your Mac, without AI.
- Export at full size, at a size for posting or small enough to send, with or without the shooting information.
- Edit one part of a photo: a richer sky, a brighter face or darker surroundings with one click, then drag the area where you want it.
- Choose your best photos: keep with P, reject with X, then show only the ones you kept. No photo is ever deleted or moved.
- Compare two photos side by side with D, and keep the better one.
- See shutter speed, aperture and ISO, with a sentence on why a photo may be noisy or blurry.
- Crop, rotate, flip and straighten. What you crop is kept, so you can bring it back.
- Change one colour without touching the others, and bend a tone curve.
- Noise reduction, sharpness, clarity and dark or light corners.
- A histogram that says in words whether highlights or shadows are lost, and marks them on the photo with J.
- Save your own looks, use them on any photo, and share them as files.
- English and Vietnamese: the app follows the language of your Mac, or your choice in the Màu Phim menu.
- Màu Phim is open source under the GNU AGPL 3.0.

## 0.2.0 - 2026-12-27

- A new native interface built with GPUI, replacing the web one.
- Keyboard shortcuts for a whole edit, listed under ⌘/ and in the menu bar.
- Notices float over the photo. Errors stay until you deal with them, and macOS tells you when an export or AI finishes while you are in another app.
- Zoom to 100% to check focus and grain.
- Copy a look to other photos, and undo it in one step.
- Opening a folder uses far less memory: about 0.8 GB instead of 3.7 GB with 24 MP photos.

## 0.1.0 - 2026-12-27

- First version: Canon CR2 and JPEG, nine film-inspired looks, AI suggestions, sliders, sets of photos, JPEG export.
