# Matrices et vecteurs — introduction progressive

Ce projet est une petite progression pour comprendre les concepts fondamentaux des mathématiques linéaires sans partir trop vite dans le formalisme.

## Idée générale

- Un vecteur est une liste de nombres. On peut le voir comme une direction dans l’espace.
- Une matrice est un tableau de nombres organisé en lignes et colonnes.
- Les opérations ne sont pas “magiques” : elles répétent simplement des calculs utiles pour transformer des directions, mesurer des angles, résoudre des systèmes, ou projeter des objets.

## Résumé des exercices

### ex00 — Addition, soustraction, multiplication par un scalaire
On additionne ou soustrait deux vecteurs (ou deux matrices) **case par case**, et on multiplie chaque case par un nombre (`scl`).
`(2, 3) + (5, 7) = (7, 10)` · `2 × (2, 3) = (4, 6)`
→ `add`, `sub`, `scl` sur `Vector` et `Matrix`. Complexité O(n).

### ex01 — Combinaison linéaire
On multiplie chaque vecteur par un coefficient, puis on additionne le tout : `a₁·v₁ + a₂·v₂ + … + aₙ·vₙ`.
`10·(1,0,0) − 2·(0,1,0) + 0.5·(0,0,1) = (10, −2, 0.5)`
→ `linear_combination(&[vecteurs], &[coefs])`, avec `mul_add` (fma) pour la précision.

### ex02 — Interpolation linéaire (lerp)
Pour aller progressivement de `u` à `v` : `lerp(u, v, t) = (1 − t)·u + t·v`.
On obtient `u` pour t = 0, le milieu pour t = 0.5 et `v` pour t = 1.
→ Une seule fonction générique (trait `Lerpable`) qui marche pour les nombres, les vecteurs et les matrices.

### ex03 — Produit scalaire
`u · v = u₁v₁ + u₂v₂ + …` : on multiplie case par case, puis on additionne.
Le résultat est positif si les deux vecteurs vont dans le même sens, nul s'ils sont perpendiculaires, négatif s'ils sont opposés.
→ `u.dot(&v)`

### ex04 — Normes (longueur d'un vecteur)
- `norm_1` : somme des valeurs absolues (distance « Manhattan »)
- `norm` : `√(x² + y² + …)`, la longueur euclidienne habituelle
- `norm_inf` : la plus grande valeur absolue

`(3, 4)` donne 7, 5 et 4.

### ex05 — Cosinus de l'angle
`cos(θ) = (u · v) / (‖u‖ × ‖v‖)` : on combine ex03 et ex04.
1 = même direction, 0 = perpendiculaires, −1 = directions opposées.
→ `angle_cos(&u, &v)`

### ex06 — Produit vectoriel (3D uniquement)
`u × v = (u₂v₃ − u₃v₂, u₃v₁ − u₁v₃, u₁v₂ − u₂v₁)`
Le résultat est un vecteur **perpendiculaire** à u et à v. On s'en sert pour calculer la normale d'une surface en 3D.
→ `cross_product(&u, &v)`

### ex07 — Multiplication matrice × vecteur et matrice × matrice
Chaque case du résultat est le **produit scalaire** d'une ligne de la 1ʳᵉ matrice et d'une colonne de la 2ᵉ.
Une matrice (m × n) multipliée par une matrice (n × p) donne une matrice (m × p).
C'est la base de toutes les transformations : rotations, agrandissements, projections.
→ `mul_vec`, `mul_mat`

### ex08 — Trace
La somme des éléments de la diagonale : `tr(A) = a₁₁ + a₂₂ + … + aₙₙ`.
→ `trace()`

### ex09 — Transposée
On échange lignes et colonnes : `Aᵀ[j][i] = A[i][j]`. Une matrice 2×3 devient une matrice 3×2.
→ `transpose()`

### ex10 — Forme échelonnée réduite (élimination de Gauss)
Avec trois opérations sur les lignes (échanger deux lignes, diviser une ligne par un nombre, soustraire un multiple d'une ligne à une autre), on fait apparaître des **pivots à 1** entourés de 0.
C'est la méthode utilisée pour résoudre les systèmes d'équations, et **le moteur des exercices 11, 12 et 13**.
→ `row_echelon()`

### ex11 — Déterminant
Ce nombre indique de combien la matrice multiplie les aires (ou les volumes). **det = 0** veut dire que l'espace est aplati et que la matrice n'est pas inversible.
Méthode : on applique Gauss pour obtenir une matrice triangulaire, on multiplie les éléments de la diagonale et on change le signe à chaque échange de lignes. Complexité O(n³).
→ `determinant()`

### ex12 — Matrice inverse
`A⁻¹` est la matrice qui annule l'effet de A : `A × A⁻¹ = I`.
Méthode : Gauss-Jordan sur `[A | I]`, qui donne `[I | A⁻¹]`. Si un pivot vaut 0, la fonction renvoie une erreur (matrice singulière).
→ `inverse() -> Result<Matrix, String>`

### ex13 — Rang
Le nombre de lignes réellement indépendantes, c'est-à-dire le **nombre de pivots** après Gauss.
`[[1,2],[2,4]]` a un rang de 1, car la 2ᵉ ligne vaut 2 fois la 1ʳᵉ.
Pour une matrice carrée n×n : rang = n ⇔ det ≠ 0 ⇔ la matrice est inversible.
→ `rank()`

### ex14 — Matrice de projection perspective
C'est la matrice 4×4 qui projette la 3D sur l'écran pour que les objets lointains apparaissent plus petits. Elle se calcule à partir de `fov` (angle de vision), `ratio` (largeur / hauteur), `near` et `far` (distances minimale et maximale affichées).
La perspective vient de la dernière ligne, qui fixe `w = −z` : ensuite, x et y sont divisés par w.
→ `projection(fov, ratio, near, far)`, et la matrice est écrite dans le fichier `proj` pour le visualiseur.

### ex15 (bonus) — Nombres complexes
Le type `Complex` (`a + bi`, avec `i² = −1`) et un trait générique `Scalar` permettent au **même code** de faire tous les exercices précédents avec des complexes.
Changements : le module `|z|` remplace la valeur absolue, et le produit scalaire utilise le conjugué (`Σ uᵢ·conj(vᵢ)`) pour qu'une longueur reste toujours réelle et positive.

Chaque exercice a son propre README détaillé dans son dossier.

## Compiler et lancer

Chaque exercice est un programme autonome :

```sh
cd ex11
rustc main.rs && ./main
```

Pour tout tester d'un coup :

```sh
for d in ex*/; do echo "== $d"; (cd "$d" && rustc main.rs -o main && ./main); done
```

## Le fil conducteur de ex10 à ex13

Les exercices 10 à 13 reposent sur **le même algorithme** : l'élimination de Gauss.

| Ex | On applique Gauss à… | On garde… |
|----|----------------------|-----------|
| 10 | A                    | la matrice échelonnée |
| 11 | A (sans normaliser)  | le produit de la diagonale, avec un signe − par échange de lignes |
| 12 | [ A \| I ]           | la moitié droite, qui vaut A⁻¹ |
| 13 | A                    | le nombre de pivots |

L'exercice 15 (bonus) réécrit tout de façon générique pour que le même code marche avec des nombres **complexes**.
