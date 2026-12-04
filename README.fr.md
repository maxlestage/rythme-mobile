# Rythme Mobile

**Des applis mobiles dans un seul fichier Rythme, pour Android et iPhone.**
L'outil et les moteurs sont écrits en Rust : pas de Java, pas de Kotlin, pas
de Swift, pas de JavaScript, pas de projet Xcode, pas de fichier de configuration.

**Site : [https://rythme-mobile-37469adf32a8.herokuapp.com/fr](https://rythme-mobile-37469adf32a8.herokuapp.com/fr)** · [English](README.md) · [Español](README.es.md)

Toute l'appli tient dans [`template/app.ry`](template/app.ry) : 20 lignes.

## Depuis un téléphone, sans ordinateur

1. Créez un dépôt sur github.com et ajoutez-y les fichiers de
   [`template/`](template) (`app.ry` et `.github/workflows/app.yml`
   suffisent).
2. Tant que le dépôt de Rythme est privé, ajoutez un secret `REPOS_TOKEN` à
   votre dépôt (Settings, Secrets and variables, Actions) : un jeton GitHub
   qui peut lire `maxlestage/Rythme`.
3. Modifiez `app.ry` dans le navigateur, puis validez (*Commit changes*).
4. L'onglet **Actions** vérifie, teste, construit l'APK sous Linux et l'IPA
   sur un Mac de GitHub, puis publie les deux dans les **Releases**. Sur
   Android, touchez le `.apk` ; pour l'iPhone, voir plus bas.

L'APK et l'IPA du modèle sont dans les
[Releases de ce dépôt](https://github.com/maxlestage/rythme-mobile/releases).

## Avec un ordinateur

```sh
cargo install --locked --git https://github.com/maxlestage/rythme-mobile rymo
rymo new mon_appli && cd mon_appli
rymo run              # l'appli dans une fenêtre
rymo check            # les erreurs, avec leur aide
rymo test             # les tests
rymo doctor           # ce qui manque pour Android et iOS
rymo build android    # dist/mon_appli.apk
rymo build ios        # dist/mon_appli.ipa (sur un Mac ; --simulator pour le simulateur)
```

Une icône ? Posez `icon.png` (carrée, 1024 × 1024) à côté de `app.ry` ; sinon
Rythme en dessine une avec la première lettre du nom de l'appli.

## Comment ça marche

- Une appli est un programme Rythme ordinaire : `app` pour les applis à
  widgets, `play` pour les dessins et jeux 2D.
- [`crates/rymo`](crates/rymo) est l'outil en ligne de commande, en Rust.
- [`crates/rymo-android`](crates/rymo-android) est le moteur Android, en Rust,
  sur la `NativeActivity` d'Android ; [`crates/rymo-ios`](crates/rymo-ios) le
  moteur iOS, en Rust, sur UIKit (crates objc2). Un toucher est un clic ; deux
  doigts affichent le clavier ; le bouton retour d'Android ferme l'appli.
- [`site/`](site) est le site de présentation, en Rythme avec Facile.

## Sur iPhone

Apple n'installe que des applis signées. Trois façons, sans Mac à vous :

- **TestFlight** (compte Apple Developer), avec une seule clé d'API App Store
  Connect : dans App Store Connect, *Utilisateurs et accès*, *Intégrations*,
  *API App Store Connect*, créez une clé d'équipe avec l'accès **Admin** ;
  donnez son ID, l'ID de l'émetteur et le texte du `.p8` en secrets
  `APP_STORE_CONNECT_KEY_ID`, `APP_STORE_CONNECT_ISSUER_ID` et
  `APP_STORE_CONNECT_KEY`, et le bundle id en variable `APP_ID`. Le workflow
  enregistre le bundle id, fait créer certificat et profil par Apple (gardés
  chiffrés dans la branche `ios-signing`), signe l'appli et l'envoie sur
  TestFlight. Une seule fois, créez l'appli dans App Store Connect (*Apps*,
  *+*, *Nouvelle app*, avec ce bundle id) : l'API ne le peut pas.
- **SideStore** ou **AltStore** (Apple ID gratuit) : ils installent l'`.ipa`
  des Releases en le signant avec votre Apple ID (à refaire tous les 7 jours).
- Dans le **simulateur** de Xcode, sur un Mac : `rymo build ios --simulator`.

Licence [MIT](LICENSE).
