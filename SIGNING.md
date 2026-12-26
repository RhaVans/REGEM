# Release signing backup

The release APK is signed with a key that exists in two places only:

1. GitHub Actions secrets on this repository: `REGEM_KEYSTORE_B64`, `REGEM_STORE_PASSWORD`, `REGEM_KEY_PASSWORD`, and `REGEM_KEY_ALIAS`.
2. The backup folder on Reza's phone: `~/.regem-signing/` inside the AntiGem home, holding `regem-release.jks`, `store-password.txt`, and `key-password.txt`. Both password files hold the same value, because Java PKCS12 keystores decrypt the private key with the store password. That was measured in CI when a first keystore with two different passwords failed signing in run 51960445100.

Rules:

- Never commit the keystore or the password files. They live outside this repository on purpose.
- Never print a password in chat, logs, commits, or issues.
- Copy the whole `~/.regem-signing` folder to a second place Reza controls, such as a computer or a second storage device. Keep the keystore and both password files together. One without the others cannot sign.
- Losing both copies means new signed releases cannot upgrade existing installs. Phones would need an uninstall and a fresh install. Data in the app would be lost on uninstall.
- Rotating the key is a new keystore plus new secrets. Old installs then refuse the new signature, so rotation is a breaking change and needs a version decision first.

The debug APK artifact needs no key material and keeps working without any of this.
