# Viewer counter

An [OpenRecord](https://openrecord.studio) plugin that shows how many people
watch your streams, as a source of your scene.

![A counter for each platform, with made-up numbers](listing/each-platform.png)

- One counter for each platform you stream to, the total, or one platform alone.
  Add the source several times to place each platform where you want.
- The logo of each platform, or your own.
- A dark or light background, or none. In a row or stacked. `12 345` or `12.3K`.

The numbers in the pictures are made up.

## Install

You need OpenRecord 0.9.0-beta.1 or later.

```sh
or plugin add https://github.com/BuuDevOff/openrecord-viewer-counter
```

The plugin is then in the Marketplace of OpenRecord. Install it, turn it on,
then in Production choose **Add source > Plugin** and pick it in the menu of the
source. The same menu holds the settings.

## Which platforms give a number

OpenRecord asks the platforms, with the accounts you linked in Settings >
Accounts, and only while you stream with it. The plugin gets the numbers and
nothing else: no account, no token, no channel name.

| Platform | Number |
|---|---|
| Twitch, Kick | yes, with a linked account |
| YouTube | yes, with a linked account, unless your channel hides it |
| TikTok, Instagram, Facebook | not yet: OpenRecord cannot ask them. The logo is shown with a dash |

A dash also means that you are not on air.

## A plugin to learn from

This is the reference plugin of OpenRecord: copy it to start yours. It uses the
[plugin kit](https://github.com/BuuDevOff/OpenRecord/blob/main/docs/guide/plugin-sdk.md).

| File | What it does |
|---|---|
| [`plugin.json`](plugin.json) | who the plugin is and the two permissions it asks for |
| [`src/main.rs`](src/main.rs) | the conversation with OpenRecord: settings, viewers, pictures |
| [`src/settings.rs`](src/settings.rs) | what the user can set on each source |
| [`src/counts.rs`](src/counts.rs) | which numbers a source shows, and how one runs to the next |
| [`src/draw.rs`](src/draw.rs) | the picture |
| [`tests/in_openrecord.rs`](tests/in_openrecord.rs) | the plugin packaged, installed and run by OpenRecord's own plugin host |
| [`openrecord-listing.json`](openrecord-listing.json) | its page on [openrecord.studio/plugins](https://openrecord.studio/plugins/) |

```sh
cargo test
cargo run --example pictures   # draws the pictures of the listing
```

[`release.yml`](.github/workflows/release.yml) builds the plugin for Windows,
Linux and macOS, and packs the three into one `.orplugin` file.

## Licence

The code is under the [MIT licence](LICENSE). The drawings of the logos come from
[Simple Icons](https://simpleicons.org) (CC0). The logos are trademarks of their
owners, used here only to name each platform: this plugin is not affiliated with
or endorsed by them.
