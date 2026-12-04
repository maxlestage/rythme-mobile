# My Rythme app

The whole app is `app.ry`. Each push builds it for Android (`.apk`) and for
the iPhone (`.ipa`, on one of GitHub's Macs): both are in the **Releases** of
this repository. An icon? `icon.png`, square, beside `app.ry`.

## Without a computer

1. While Rythme's repository is private: add a `REPOS_TOKEN` secret (Settings,
   Secrets and variables, Actions), a GitHub token that can read it.
2. Edit `app.ry` on github.com (the pencil icon), then *Commit changes*.
3. Open the **Actions** tab: the build takes a few minutes.
4. Open **Releases** on the phone. Android: tap the `.apk` (Android asks once
   to allow installs from the browser). iPhone: TestFlight (below), or SideStore/AltStore.

## TestFlight (an Apple Developer account)

1. App Store Connect, *Users and Access*, *Integrations*, *App Store Connect
   API*: a team key with the **Admin** access. Download its `.p8` (only once).
2. Secrets: `APP_STORE_CONNECT_KEY_ID` (the key id),
   `APP_STORE_CONNECT_ISSUER_ID` (the issuer id), `APP_STORE_CONNECT_KEY` (the
   text of the `.p8`). Variable: `APP_ID`, the bundle id (`com.you.tempo`).
3. Run the workflow: Apple makes the certificate and the profile, kept
   encrypted in the branch `ios-signing`.
4. Once: App Store Connect, *Apps*, *+*, *New App*, with that bundle id.
5. Each push then goes to TestFlight: the TestFlight app installs it.

## With a computer

```sh
rymo run              # the app in a window
rymo check            # the mistakes, with their help
rymo build android    # dist/<app>.apk
rymo build ios        # dist/<app>.ipa, on a Mac
```

---

**Français.** Toute l'appli est dans `app.ry`. Modifiez-le sur github.com
depuis le téléphone : chaque envoi construit l'APK et l'IPA, dans les
**Releases**.

**Español.** Toda la app está en `app.ry`. Edítalo en github.com desde el
móvil: cada envío construye el APK y el IPA, en las **Releases**.
