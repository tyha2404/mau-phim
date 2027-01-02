<p align="center"><img src="packaging/macos/icon.svg" width="96" height="96" alt="" /></p>

# MauPhim

**A photo editor for beginners on macOS: few buttons, one plain sentence under every slider, and AI that shows you what it moved.**

The name comes from *màu phim*, Vietnamese for "film colour". [Đọc bằng tiếng Việt](README.vi.md) · [Changelog](CHANGELOG.md) · [Report a bug](https://github.com/tyha2404/mau-phim/issues)

![MauPhim with a photo, six camera makers and their film looks below it, and the sliders AI has moved](docs/img/mau-phim.png)
*Shown with a CC0 test photo and example edits.*

Most RAW editors ask you to learn them first. MauPhim opens your folder, offers 34 film-inspired looks across six camera makers (Fujifilm, Ricoh GR, Leica, Nikon, Sony and Canon) on your own photo, and explains each slider in everyday words. Ask AI for a mood and it sets the sliders for you, so you can see how the look was made and change it. It is a native app written in Rust, and it never touches your originals.

> **Early version.** It is built and tested for the Canon EOS M3 on one Mac. The interface is in English and Vietnamese.

## What it does

- **Opens** Canon RAW (`.CR2`) and JPEG photos, a folder at a time.
- **34 film-inspired looks across six camera makers** (Fujifilm, Ricoh GR, Leica, Nikon, Sony and Canon), each previewed on your own photo, with an adjustable strength and film grain.
- **AI that does not repaint your photo.** It only suggests a look and slider values. Every slider it moved shows where it came from, and one step undoes it.

  ![AI answers, then three sliders move and leave a yellow mark from their old position](docs/img/ai-sliders.gif)

  *An example answer; a real one takes longer.*
- **One-button fixes** that run on your Mac without AI: balance light and colour, or level a tilted horizon.
- **Crop, rotate and straighten**, with common frame shapes. The cropped part is never thrown away.
- **Sliders** for exposure, white balance, contrast, highlights, shadows, saturation and grain.
- **Find the sharpest**: compares similar shots in a folder and points out the sharpest one and the blurry ones, and remembers that when you reopen the folder. It only suggests; one button rejects the softer and blurry ones if you want. The same button also asks Claude for a second opinion on each series, after you agree.
- **Camera colours for RAW**: photos open looking like the JPEG your camera made, learned from the file itself. One button gives a softer base instead.
- **Lens correction** for the Canon EF-M 15-45mm on the EOS M3: one button straightens bent lines, and evens out dark corners and colour fringes on RAW photos.
- **More when you want it**, in its own tab: eight single colours, tone curves, noise reduction, sharpness, clarity, vignette and a histogram that explains itself.
- **Remove spots**: click a blemish, dust or a small object and it is gone. Click its ring to bring it back.
- **Parts of a photo**: a richer sky, a brighter face or darker surroundings, then drag the area where you want it. Click a colour to change only that colour, so a darker sky leaves the trees alone.
- **Picking the good ones**: RAW photos show at once as you step through them. Keep, reject, filter, compare two photos side by side, then move the rejected ones to the Trash in one go. Pick several photos to keep, reject or trash them together.
- **Export for a purpose**: full size, for posting or for sending, with or without the shooting information.
- **Your own looks**, saved, reused and shared as small files.
- **Non-destructive.** Your files are never changed, and never leave their folder unless you confirm moving photos to the Trash. Edits live in a hidden `.mauphim` folder next to the photos, so they travel with them.
- **Whole sets.** Copy a look to many photos, undo it in one step, export them together.
- **100% zoom** that matches the exported file, before JPEG compression.
- **Fast.** On an Apple Silicon Mac, a 24 MP photo takes about 0.01 s to process for each step of a slider, and about 1.3 s to export.

## Install

**macOS** (Apple silicon, macOS 12 or later), quick install:

```sh
curl -fsSL https://raw.githubusercontent.com/tyha2404/mau-phim/main/scripts/install.sh | sh
```

Or download a package from [Releases](https://github.com/tyha2404/mau-phim/releases):

| Platform | Package |
| --- | --- |
| macOS (Apple Silicon) | `.dmg`, `.zip` |

> **macOS:** if the app is blocked as coming from an unidentified developer, run
> `xattr -cr "/Applications/MauPhim.app"` once (or choose **System Settings → Privacy & Security → Open Anyway**).

Or build and install from source with [Rust](https://rustup.rs) and the Xcode Command Line Tools:

```sh
git clone https://github.com/tyha2404/mau-phim.git
cd mau-phim
scripts/package-macos.sh     # builds dist/MauPhim.app, .dmg, .zip and SHA256SUMS (add --universal for Intel + Apple silicon)
scripts/install.sh --local   # installs MauPhim.app into /Applications
```

Keep the app in `/Applications`, so that macOS can show its notifications.

## Keyboard

| Key | Action |
|---|---|
| ← → ↑ ↓ | Change photo |
| ⌘1…⌘5 | Open a tab: colour, detail, areas, spots, crop |
| 1…9, 0 | Pick a look in the open camera maker, remove it |
| [ ] and ; ' | Darker/brighter, cooler/warmer |
| Z or double-click | Zoom to 100% |
| Pinch, mouse wheel, or ⌘ and scroll | Zoom in or out at the pointer, up to 400% |
| P, X | Keep, reject |
| ⇧P, ⇧X | Keep or reject, then go to the next photo |
| D | Compare two photos |
| C, ⌘[ ⌘] | Crop, rotate |
| J | Mark pure white and pure black |
| hold `\` | See the original |
| ⌘Z, ⇧⌘Z, ⌘⌫ | Undo, redo, reset |
| ⌘C, ⌘V | Copy a look to other photos |
| Space, ⌘A, Esc | Select photos, stop selecting |
| A | Balance light and colour |
| ⌘↩ | Ask AI |
| ⌘E | Export |
| ⌘/ | All shortcuts |

## AI and your privacy

AI is optional and needs [Claude Code](https://claude.com/claude-code), signed in on your Mac. When you press the button, and only then, the app sends Anthropic a copy shrunk to 1000 px without the date, camera or location, your reference photo if you chose one, and what you typed. The AI then sees the edited copy so it can fix its own work (up to twice). If you type a style, it may search the web using words about that style. It asks before the first time. Everything else works offline, and the app collects nothing.

## Roadmap

1. More ways to pick an area: brush, sky or people found for you
2. Straighten buildings
3. Correction for more lenses, more cameras, more export formats

Details and known limits: [docs/roadmap.md](docs/roadmap.md) (Vietnamese).

[RapidRAW](https://github.com/CyberTimon/RapidRAW) is the inspiration for much of this list. If you need those features today, or Windows, Linux and Android, use it.

## Contributing

Bug reports, RAW samples and pull requests are welcome: see [CONTRIBUTING.md](CONTRIBUTING.md). For security problems, see [SECURITY.md](SECURITY.md).

## Thanks

[rawler](https://github.com/dnglab/dnglab) reads the RAW files, [GPUI](https://github.com/zed-industries/zed) draws the interface, [raw.pixls.us](https://raw.pixls.us) provides the CC0 test photo shown above, and [Archivo](https://github.com/Omnibus-Type/Archivo) is the typeface.

## License

[GNU AGPL 3.0](LICENSE): you may use, change and share MauPhim, and versions you share must stay open under the same license. Licenses of the libraries inside: [THIRD_PARTY_LICENSES.txt](THIRD_PARTY_LICENSES.txt).

The looks are made by eye and contain no manufacturer data. Maker and look names only describe a style. MauPhim is not affiliated with Fujifilm, Ricoh, Leica, Nikon, Sony, Canon or Anthropic.
