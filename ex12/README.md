# Exercice 12 — Matrice inverse

L'inverse de A est la matrice A⁻¹ telle que :

```
A × A⁻¹ = A⁻¹ × A = I      (I = matrice identité)
```

Si A est une transformation (rotation, étirement…), A⁻¹ est la transformation qui **annule** son effet.

- `A = 2 × I` (tout doubler) donne `A⁻¹ = 0.5 × I` (tout diviser par 2)
- Une rotation de +30° a pour inverse une rotation de −30°

**Condition :** A doit être carrée et **det(A) ≠ 0** (voir ex11). Une matrice qui aplatit l'espace a perdu de l'information, et on ne peut pas la retrouver.

## Méthode : Gauss-Jordan sur la matrice augmentée

On colle l'identité à droite de A :

```
[ 8  5 -2 | 1 0 0 ]
[ 4  7 20 | 0 1 0 ]
[ 7  6  1 | 0 0 1 ]
```

Puis on applique les opérations de ex10 à **toute la ligne** (les 2n colonnes), jusqu'à ce que la partie gauche devienne I :

```
[ A | I ]   ──────►   [ I | A⁻¹ ]
```

### Pourquoi ça marche ?

Chaque opération sur les lignes revient à multiplier à gauche par une petite matrice « élémentaire » E. Après toutes les étapes :

```
E_k … E_2 E_1 × A = I     ⇒     E_k … E_2 E_1 = A⁻¹
```

La partie droite, qui valait I au départ, a subi exactement les mêmes multiplications. Elle vaut donc `E_k … E_1 × I = A⁻¹`.

## Le code ([main.rs](main.rs))

1. Construire `[A | I]` : n lignes, 2n colonnes.
2. Pour chaque colonne `c` :
   - choisir le plus grand pivot (en valeur absolue) sur les lignes `c` et suivantes, puis l'échanger avec la ligne `c`
   - si le pivot vaut ≈ 0 : **erreur**, la matrice est singulière
   - diviser la ligne par le pivot, qui devient 1
   - soustraire cette ligne à **toutes** les autres (au-dessus *et* en dessous) pour mettre des 0 dans la colonne `c`. C'est la partie « Jordan ».
3. Garder les colonnes `n..2n` : c'est A⁻¹.

La fonction renvoie un `Result<Matrix<f32>, String>` : `Ok(inverse)` ou `Err(message)` si l'inverse n'existe pas. C'est la façon idiomatique de gérer une erreur en Rust, plutôt qu'un `panic!`.

Complexité : O(n³) en temps, O(n²) en espace.

## Résultats

```
I₃                       → I₃
2 × I₃                   → 0.5 × I₃
[[8,5,-2],[4,7,20],[7,6,1]] →
  [ 0.64942527,  0.09770115, -0.6551724 ]
  [-0.7816092,  -0.1264368,   0.9655172 ]
  [ 0.14367816,  0.07471265, -0.20689656]
[[1,2],[2,4]]            → Erreur : singulière
```

Petite vérification : chaque coefficient est un cofacteur divisé par det = −174. Par exemple 0.649425 ≈ −113 / −174.
