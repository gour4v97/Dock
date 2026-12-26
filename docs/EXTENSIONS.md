# Launcher extensions

An extension is a small script on your PC that adds results to the launcher. It gets the text you type after its keyword and returns a list of results.

## Make one

1. In **Settings → System → Extensions**, choose **Open folder**. This is `%APPDATA%\com.gourav.dock\extensions`.
2. Make a folder there, for example `dice`, with the two files below.
3. Go back to Settings and turn the extension on.
4. Open the launcher and type `dice 20`.

`manifest.json`

```json
{
  "format": 1,
  "name": "Dice",
  "description": "Roll a die",
  "keyword": "dice"
}
```

| Field | |
| --- | --- |
| `format` | Always `1` |
| `name` | Shown in Settings and beside each result |
| `description` | Optional |
| `keyword` | One word. Your script runs when the launcher's text starts with it and a space |

`main.js`

```js
function search(query) {
  const sides = Number(query) || 6;
  const roll = 1 + Math.floor(Math.random() * sides);
  return [
    { title: `You rolled ${roll}`, subtitle: `Die with ${sides} sides`, icon: '🎲', copy: String(roll) },
    { title: 'How dice work', open: 'https://en.wikipedia.org/wiki/Dice' }
  ];
}
```

`search` gets the text after the keyword, which can be empty, and returns a list or a promise of one. The launcher shows the first 8 results:

| Field | |
| --- | --- |
| `title` | Required |
| `subtitle` | Optional |
| `icon` | Optional, one emoji or up to two letters |
| `copy` | Text to copy when the result is chosen, up to 10,000 characters |
| `open` | A web address to open in the browser when the result is chosen |

Every result needs `copy` or `open`. If it has both, `copy` is used.

After changing `main.js`, open the launcher again to use the new version. Mistakes in the script are shown in the launcher, and mistakes in the manifest in Settings.

## What a script can and can't do

- It is off until you turn it on.
- It only sees what is typed after its keyword.
- It runs in a sandbox without access to the internet, your files, other programs or Dock Studio itself. It can't load more code.
- It can't act by itself. Copying and opening happen only when you choose a result, and each result says which it does and which site it opens.
- It has one second to answer. After that it is stopped.
- Variables keep their values only until the launcher opens again.

A web address can carry text to the site it opens, including what you typed. As with any code, only add extensions from people you trust.

`main.js` can be up to 256 KB, and up to 50 extensions are read.
