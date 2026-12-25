# Releasing

Pushing a `v*` tag builds the installer, signs it, checks the signature and publishes a GitHub release. Installed copies find it through `latest.json` on the newest release and only install it if the signature matches the public key they were built with.

## Once: create the signing key

Do this on your own computer.

1. Create the key and choose a password when asked:

   ```powershell
   pnpm tauri signer generate -w "$HOME\.tauri\dock.key"
   ```

   This writes `dock.key` (private) and `dock.key.pub` (public).

2. Back up `dock.key` and its password somewhere safe, such as a password manager. Never commit or share them. **If you lose them, copies that are already installed can no longer update.** People would have to download a new installer by hand.

3. On GitHub, open **Settings → Secrets and variables → Actions** and add two repository secrets:

   | Name | Value |
   | --- | --- |
   | `TAURI_SIGNING_PRIVATE_KEY` | the whole contents of `dock.key` |
   | `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` | the password from step 1 |

4. Paste the contents of `dock.key.pub` into `plugins.updater.pubkey` in `src-tauri/tauri.conf.json` and commit it. The public key is safe to share.

## Every release

1. Set the new version in `src-tauri/tauri.conf.json`, `src-tauri/Cargo.toml` and `package.json`.
2. Add a `## x.y.z` section to `CHANGELOG.md`. It appears on the About page, in the update prompt and on the GitHub release.
3. Commit, then tag that commit and push the tag:

   ```powershell
   git tag v0.1.0
   git push origin v0.1.0
   ```

The job stops before building if the tag, version, changelog, public key or secret is missing or doesn't match, and stops before publishing if the signature is wrong.

A version with a suffix, such as `v0.2.0-beta.1`, is published as a pre-release and is not offered as an update.

## Not covered yet

The installer has no Windows code-signing certificate, so SmartScreen warns the first time someone runs it. That is separate from the updater key.
