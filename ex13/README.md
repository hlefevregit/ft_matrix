# Exercice 13 — Rang d'une matrice

Le rang est le **nombre de lignes vraiment indépendantes**, c'est-à-dire le nombre de « directions » distinctes que contient la matrice.

```
[1, 2]
[2, 4]     ← = 2 × ligne 1, n'apporte rien de nouveau   → rang 1
```

Propriétés utiles :

- rang ≤ min(nb lignes, nb colonnes)
- matrice carrée n×n : **rang = n ⇔ det ≠ 0 ⇔ inversible** (cela relie ex11, ex12 et ex13)
- rang des lignes = rang des colonnes (théorème)

## Méthode

Après échelonnement (ex10), les lignes dépendantes deviennent des **lignes de zéros**. Le rang est donc simplement le **nombre de pivots**.

```
[ 1  2  0  0 ]          [ 1  2  0  0 ]   ← pivot
[ 2  4  0  0 ]   ───►   [ 0  0  1  1 ]   ← pivot
[-1  2  1  1 ]          [ 0  0  0  0 ]   ← ligne nulle
                                          → rang = 2
```

## Le code ([main.rs](main.rs))

C'est la boucle de `row_echelon` de ex10, simplifiée :

- `r` est l'indice de la ligne où placer le prochain pivot. Ce compteur **est** le nombre de pivots trouvés.
- Pour chaque colonne : chercher une ligne non nulle à partir de `r`. S'il n'y en a pas, passer à la colonne suivante.
- Sinon : échanger, éliminer **en dessous** seulement, puis `r += 1`.
- Pas besoin de normaliser le pivot à 1 ni d'éliminer au-dessus : on ne fait que compter.

On renvoie `r`. Cela fonctionne aussi pour une matrice **non carrée** (exemple 4×3 ci-dessous).

## Résultats

```
I₃                                        → 3
[[1,2,0,0],[2,4,0,0],[-1,2,1,1]]          → 2
[[8,5,-2],[4,7,20],[7,6,1],[21,18,7]]     → 3
[[1,2],[2,4]]                             → 1
matrice nulle                             → 0
```
