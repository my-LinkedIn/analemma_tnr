# ☀️ Analemme du Soleil — Antananarivo

Ce projet génère une représentation SVG de l’analemme du Soleil pour la localisation d’Antananarivo (Madagascar), à partir de modèles astronomiques simplifiés (équation du temps + déclinaison solaire).

Le résultat est une courbe en forme de “8” représentant la position apparente du Soleil à heure fixe sur une année complète.

---

## 📊 Aperçu

- 📍 Localisation : Antananarivo (~18.9°S, 47.5°E)
- 🧮 Modèle : approximation de l’équation du temps + déclinaison solaire
- 🎨 Sortie : fichier SVG vectoriel
- 📱 Format optimisé pour visualisation web et réseaux sociaux

---

## ⚙️ Fonctionnalités

- Calcul de l’analemme sur 365 jours
- Génération de trajectoire SVG
- Mise à l’échelle cartographique (compression verticale volontaire)
- Export fichier prêt pour publication (LinkedIn / web / impression)

---

## 🦀 Compilation & exécution

### Prérequis
- Rust (édition stable recommandée)

### Lancer le projet

```bash
cargo build
cargo run
````

### Résultat

Un fichier SVG est généré :

```
analemme_linkedin.svg
```

---

## 📐 Note sur le rendu

La représentation utilise une **mise à l’échelle non uniforme (X/Y)** afin de :

* préserver la lisibilité de la courbe en “8”
* adapter le rendu aux formats numériques modernes
* agir comme une projection cartographique visuelle

Cette transformation est volontaire et n’affecte pas les calculs astronomiques sous-jacents.

---

## 📁 Structure du projet

```
src/
 └── main.rs   # génération de l’analemme + export SVG
```

---

## 📜 Licence

Ce projet est sous licence MIT.


---

## ✨ Auteur

Projet généré pour exploration scientifique, visualisation de données et expérimentation Rust + astronomie par @menjaraz.
