# Releasing the launcher

Besides the code, this repository holds what installed launchers read from the
internet:

- `news.txt`: the launcher's own news, shown on Home.
- `registry.json`: the list of projects. It is also built into the launcher, for
  when it cannot be read online, so adding a project needs no release.
- Its Releases: the Windows installer, portable zip and Linux AppImage, from where the launcher
  updates itself.

An update is
only installed when it is signed with the launcher's private key, so a release
nobody but the key's owner made is refused.

Only the launcher is released this way. Projects are never published built.

## Once: the signing key

1. On your PC, in the repository folder:

   ```
   npx @tauri-apps/cli@2 signer generate -w nicolauncher.key
   ```

   It asks for a password and writes `nicolauncher.key` (private) and
   `nicolauncher.key.pub` (public).

2. Keep `nicolauncher.key` and its password somewhere safe, outside the
   repository. **If they are lost, launchers already installed can never be
   updated again**: they only trust this key. Never commit the private key.

3. In GitHub: Settings > Secrets and variables > Actions > New repository secret.
   - `TAURI_SIGNING_PRIVATE_KEY`: the whole content of `nicolauncher.key`
   - `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`: the password

4. Put the content of `nicolauncher.key.pub` in `src-tauri/tauri.conf.json`,
   as `plugins.updater.pubkey`. The public key is not a secret.

## Each release

1. Add the release's entry to `news.txt`, starting with `Launcher X.Y.Z: `
   (the new version), and merge it before tagging. When a user presses the
   launcher's Update, it shows the entries of every version newer than the
   running one and asks before updating; without the entry it updates
   straight away. Launchers updated from an older version, which did not ask,
   show them on their first start instead.
2. Set the new version in `Cargo.toml` (`[workspace.package] version`) and in
   `src-tauri/tauri.conf.json` (`version`). Merge that.
3. Tag it and push the tag:

   ```
   git tag v0.2.0
   git push origin v0.2.0
   ```

The Release workflow checks that the tag matches both versions. It builds the
Windows installer and portable zip alongside the Linux AppImage from that tag.
Ubuntu also tests the AppImage and cross-builds all five games using synthetic
inputs. Game binaries are never uploaded.

A separate job signs all three launcher packages with the existing Tauri key,
verifies the signatures against the public key and writes one `latest.json`.
The updater reads `releases/latest/download/latest.json` and selects
`windows-x86_64`, `windows-x86_64-portable` or `linux-x86_64`. The AppImage
is signed as a raw file. A single stable release carries all seven files.
The Linux beta label applies only to the AppImage.

Packaging pull requests rehearse signing with a disposable key. They cannot
publish. For a failed build, fix or rerun the failed jobs before announcing the
release. There is no separate Linux version or tag to push.

For v0.4.32 only, once all seven public downloads match the build, the workflow
retires the six original Linux alpha pre-releases and their assets. Their Git
tags remain. A failed download check leaves the alphas in place.

## Not covered yet

The installer is not code-signed for Windows (a paid certificate), so
SmartScreen warns on the first install. That is separate from the update
signature above.
