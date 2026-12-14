# Exercice 11 — Déterminant

Le déterminant est un nombre associé à une matrice **carrée**. Il dit de combien la matrice « multiplie les volumes ».

## Intuition

Applique la matrice à un carré unité (en 2D) ou à un cube unité (en 3D) :

- `|det| = 2` : l'aire (ou le volume) est multipliée par 2
- `det = 0` : la forme est **aplatie** (le carré devient un segment). La matrice perd une dimension, donc on ne peut pas revenir en arrière : **pas d'inverse**.
- `det < 0` : l'espace est **retourné**, comme dans un miroir

Exemple : `[[2,0,0],[0,2,0],[0,0,2]]` double chaque axe, donc le volume est multiplié par 2 × 2 × 2 = **8**.

## Les formules « à la main »

- 2×2 : `det [[a,b],[c,d]] = ad − bc`
- 3×3 et plus : développement par cofacteurs (Laplace). C'est récursif et coûte **O(n!)**, donc c'est trop lent dès que n grandit.

## Ce que fait le code : l'élimination de Gauss, en O(n³)

Une propriété clé : le déterminant d'une matrice **triangulaire** est le **produit de sa diagonale**.

```
| 2  3  1 |
| 0  4  5 |   → det = 2 × 4 × 6 = 48
| 0  0  6 |
```

On transforme donc la matrice en matrice triangulaire (comme ex10), en suivant l'effet de chaque opération :

| Opération sur les lignes            | Effet sur det        |
|-------------------------------------|----------------------|
| Échanger deux lignes                | det → **−det**       |
| Ajouter k × ligne_j à ligne_i       | **inchangé**         |
| Multiplier une ligne par k          | det → k × det        |

Le code n'utilise que les deux premières. Il n'y a donc qu'une chose à suivre : **le nombre d'échanges**.

Algorithme ([main.rs](main.rs)), pour chaque colonne `c` :

1. Chercher un pivot dans la colonne `c`, sur les lignes `c` et suivantes. On prend le plus grand en valeur absolue (**pivot partiel**), ce qui limite les erreurs d'arrondi.
2. Pas de pivot non nul : la colonne est vide, donc **det = 0**.
3. Si le pivot est sur une autre ligne : échange, et `det = -det`.
4. `det *= pivot` : le pivot est un élément de la diagonale finale.
5. Annuler tout ce qui est sous le pivot : `ligne_i -= (m[i][c] / pivot) × ligne_c`.

`mul_add` (fma) calcule `a × b + c` en une seule opération, ce qui est plus précis. Le sujet l'encourage.

## Résultats

```
[[1,-1],[-1,1]]                     → 0
2 × I₃                              → 8
[[8,5,-2],[4,7,20],[7,6,1]]         → -173.99998   (≈ -174)
matrice 4×4 du sujet                → 1031.9999    (≈ 1032)
```

> **Pourquoi pas exactement -174 ?** Un `f32` n'a qu'environ 7 chiffres significatifs, et les divisions (`m[i][c] / pivot`) produisent des nombres comme 0.5714285… qui ne sont pas représentables exactement. L'erreur est de l'ordre de 1e-5 en relatif, ce qui est normal. Si le correcteur pose la question, c'est la réponse à donner.

## Lancer

```sh
rustc main.rs && ./main
```
