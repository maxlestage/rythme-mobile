# Rythme Mobile

**Des applis mobiles dans un seul fichier Rythme.** L'outil et le moteur
Android sont écrits en Rust : pas de Java, pas de Kotlin, pas de JavaScript,
pas de fichier de configuration.

**Site : [https://rythme-mobile-37469adf32a8.herokuapp.com/fr](https://rythme-mobile-37469adf32a8.herokuapp.com/fr)** · [English](README.md) · [Español](README.es.md)

Toute l'appli tient dans [`template/app.ry`](template/app.ry) : 20 lignes.

## Depuis un téléphone, sans ordinateur

1. Créez un dépôt sur github.com et ajoutez-y les fichiers de
   [`template/`](template) (`app.ry` et `.github/workflows/android.yml`
   suffisent).
2. Tant que le dépôt de Rythme est privé, ajoutez un secret `REPOS_TOKEN` à
   votre dépôt (Settings, Secrets and variables, Actions) : un jeton GitHub
   qui peut lire `maxlestage/Rythme`.
3. Modifiez `app.ry` dans le navigateur, puis validez (*Commit changes*).
4. L'onglet **Actions** vérifie, teste et construit l'APK, puis le publie
   dans les **Releases**. Ouvrez la release sur le téléphone et touchez le `.apk`.

L'APK du modèle est dans les
[Releases de ce dépôt](https://github.com/maxlestage/rythme-mobile/releases).

## Avec un ordinateur

```sh
cargo install --locked --git https://github.com/maxlestage/rythme-mobile rymo
rymo new mon_appli && cd mon_appli
rymo run              # l'appli dans une fenêtre
rymo check            # les erreurs, avec leur aide
rymo test             # les tests
rymo doctor           # ce qui manque pour construire pour Android
rymo build android    # dist/mon_appli.apk
```

## Comment ça marche

- Une appli est un programme Rythme ordinaire : `app` pour les applis à
  widgets, `play` pour les dessins et jeux 2D.
- [`crates/rymo`](crates/rymo) est l'outil en ligne de commande, en Rust.
- [`crates/rymo-android`](crates/rymo-android) est le moteur Android, en Rust,
  sur la `NativeActivity` d'Android. Un toucher est un clic ; deux doigts
  affichent le clavier ; le bouton retour ferme l'appli.
- [`site/`](site) est le site de présentation, en Rythme avec Facile.

L'iPhone viendra plus tard : voir la [feuille de route](ROADMAP.md).
Licence [MIT](LICENSE).
