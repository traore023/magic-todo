<div align="center">

<img src="assets/icon.png" width="96" height="96" alt="Icône de Magic To-Do" />

# Magic To-Do

**Vos tâches du jour, toujours sous les yeux.**

Une petite bulle flottante posée au bord de l'écran, qui affiche le nombre de tâches qu'il reste à faire *aujourd'hui*.
Un clic, on coche, on retourne au travail.

[English](README.md) · [Fonctionnalités](#fonctionnalités) · [Installation](#installation) · [Compiler](#compiler-depuis-les-sources) · [Contribuer](CONTRIBUTING.md)

<br />

<img src="docs/screenshots/panel-light.jpg" width="300" alt="Panneau des tâches du jour, thème clair" />
&nbsp;&nbsp;
<img src="docs/screenshots/panel-dark.jpg" width="300" alt="Panneau des tâches du jour, thème sombre" />

</div>

---

## Pourquoi Magic To-Do ?

Les applis de notes et de tâches rangent très bien les tâches… dans une fenêtre qu'on n'ouvre jamais.
Magic To-Do fait une chose différemment : **les tâches qu'il reste aujourd'hui sont toujours à l'écran**, sous
forme de pastille sur une bulle flottante, comme un compteur de nouveaux messages. Les tâches prévues
pour d'autres jours restent cachées jusqu'à leur jour.

## Fonctionnalités

**La bulle**

- Toujours au premier plan, sur tous les bureaux, jamais dans la barre des tâches.
- Déplaçable partout. Elle s'aimante au bord le plus proche (désactivable) et retient sa place.
- Une pastille rouge indique le nombre de tâches restantes aujourd'hui. Une coche verte quand tout est fait.
- Taille réglable (petite, moyenne, grande ou de 30 à 80 px) et opacité au repos.
- Clic droit pour les actions rapides ; on peut la masquer et la retrouver depuis la barre système ou le raccourci.

**Le panneau du jour** (clic sur la bulle)

- Ajout en un clic : le champ s'ouvre sur une petite fenêtre avec un grand champ de texte, la priorité, le jour
  (aujourd'hui, demain ou une date précise) et une heure facultative. <kbd>Entrée</kbd> ajoute, <kbd>Échap</kbd> ferme. Une tâche avec une heure envoie une notification à cette heure.
- Tri au choix, à droite du champ d'ajout : votre ordre (glisser), priorité, heure ou date d'ajout.
- Trois priorités (haute, moyenne, basse), visibles à la couleur du rond devant chaque tâche. On les choisit
  avec le petit drapeau, ou en tapant `!1`, `!2` ou `!3` dans une nouvelle tâche. Aucune priorité par défaut.
- La bulle s'efface tant que le panneau est ouvert.
- Uniquement les tâches **du jour**. Une tâche cochée disparaît, avec « Annuler » pendant quelques secondes.
- « Faites aujourd'hui » : un clic affiche ce qui est déjà fait aujourd'hui, barré en vert, et permet de le rouvrir.
- Le panneau grandit avec la liste (jusqu'à environ 80 % de l'écran, ensuite il défile) et s'élargit en tirant son bord.
- Double-clic pour renommer, glisser pour réordonner, un clic pour reporter à demain.
- **À venir** : les tâches des jours suivants, groupées par jour.
- **Historique** : tout ce qui a été fait, jour par jour, avec recherche et « Refaire aujourd'hui ».

**Report automatique** des tâches non terminées au lendemain (désactivable ; elles apparaissent alors « En retard »).

**Rappels** : une notification toutes les heures, toutes les 2 h ou à la fréquence choisie, qui dit où vous en êtes (« Il te reste 4 tâches sur 9, belle progression »). Cocher la dernière tâche du jour déclenche une petite fête avec confettis.

**Pauses écran** : toutes les *N* minutes, un écran sombre et apaisant couvre tous les moniteurs, avec un carillon doux qui monte peu à peu, une grenouille endormie, un compte à rebours et un message sympa qui vous appelle par votre prénom (38 par langue, dont des messages du soir). « Reporter » et « Je continue » restent toujours disponibles. L'écran montre aussi les pauses du jour, celles non respectées en rouge, et insiste gentiment si vous les sautez souvent. Une pause n'est qu'une fenêtre par-dessus les autres : vos compilations, téléchargements et agents IA continuent de tourner.

**Et aussi** : un accueil au premier lancement (prénom, puis visite guidée des réglages), plage active (heures et jours) pour les rappels et les pauses, sons réglables (un interrupteur coupe tout), thème clair / sombre / système,
français, anglais, turc, allemand et espagnol, lancement au démarrage, raccourci clavier global (<kbd>⌘/Ctrl</kbd>+<kbd>⌥/Alt</kbd>+<kbd>B</kbd> par défaut),
export / import JSON. Les données restent sur votre ordinateur (SQLite local) : pas de compte, pas de cloud, pas de télémétrie.

## Installation

Téléchargez l'installeur de votre système dans la [dernière version](https://github.com/traore023/magic-todo/releases/latest) :

| Votre ordinateur                            | Fichier                                      |
| ------------------------------------------- | -------------------------------------------- |
| Mac avec puce Apple (M1 et plus récents)    | `Magic-To-Do-x.y.z-macOS-Apple-Silicon.dmg` |
| Mac avec processeur Intel                   | `Magic-To-Do-x.y.z-macOS-Intel.dmg`         |
| Windows 10 ou 11                            | `Magic-To-Do-x.y.z-Windows-Setup.exe`       |
| Linux                                       | `.AppImage` (toutes distributions), `.deb` ou `.rpm` |

Vous ne savez pas quel Mac vous avez ? Menu Apple → *À propos de ce Mac* : « Puce Apple M… » ou « Processeur … Intel ».

Les installeurs ne sont pas encore signés, votre système affiche donc un avertissement la première fois :

- **macOS :** ouvrez l'appli une fois, puis allez dans Réglages Système → Confidentialité et sécurité et cliquez sur
  *Ouvrir quand même*. Si macOS dit que l'appli est « endommagée », lancez
  `xattr -dr com.apple.quarantine "/Applications/Magic To-Do.app"` puis rouvrez-la.
- **Windows :** sur l'écran « Windows a protégé votre ordinateur », cliquez sur *Informations complémentaires*, puis sur *Exécuter quand même*.
- **Linux :** rendez d'abord l'AppImage exécutable : `chmod +x Magic-To-Do-*.AppImage`.

Magic To-Do se loge dans la barre des menus (macOS) ou la zone de notification (Windows, Linux). On la quitte depuis là.

## Compiler depuis les sources

Prérequis : [Rust](https://rustup.rs) ≥ 1.92, [Node.js](https://nodejs.org) ≥ 20.19 et les
[prérequis Tauri](https://v2.tauri.app/start/prerequisites/) de votre système.

```bash
npm install
npm run app:dev      # lance l'appli avec rechargement à chaud
npm run app:build    # fabrique les installeurs dans src-tauri/target/release/bundle
npm run dev          # interface seule dans le navigateur, avec des données fictives
npm test && (cd src-tauri && cargo test)
```

L'architecture et les limites connues (Wayland, applis plein écran sur macOS) sont
détaillées dans le [README anglais](README.md#how-it-works).

## Confidentialité et sécurité

Pas de compte, pas de serveur, pas de statistiques : Magic To-Do ne fait aucune requête réseau.
Pour signaler une faille, merci de passer par un canal privé, voir [SECURITY.md](SECURITY.md).

## Politique de signature du code

Les installeurs Windows seront signés grâce à la signature gratuite que la
[SignPath Foundation](https://signpath.org) offre aux projets open source. La demande est en cours : d'ici là,
l'installeur Windows n'est pas signé. Les versions macOS ont une signature ad hoc ; la notarisation par Apple
suivra. Le détail des rôles et des règles est dans la [Code signing policy](README.md#code-signing-policy).

## Licence

[MIT](LICENSE) © 2026 contributeurs de Magic To-Do.
