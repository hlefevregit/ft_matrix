# Exercice 15 (bonus) — Espaces vectoriels complexes

## Les nombres complexes en 30 secondes

Un complexe s'écrit `z = a + bi`, avec `i² = -1`. On peut le voir comme un **point du plan** (a, b).

| Opération | Formule |
|-----------|---------|
| addition       | `(a+bi) + (c+di) = (a+c) + (b+d)i` |
| multiplication | `(a+bi)(c+di) = (ac − bd) + (ad + bc)i` |
| conjugué       | `conj(a+bi) = a − bi` |
| module         | `|a+bi| = √(a² + b²)`, la distance à l'origine |
| division       | `z / w = z × conj(w) / |w|²` |

Multiplier par `i` fait **tourner de 90°**. C'est pour cela que les complexes servent aux rotations, aux signaux et à la physique quantique.

## L'idée de l'exercice

Les algorithmes de ex00 à ex13 n'utilisent que `+ − × ÷` et le test « est-ce zéro ? ». Les complexes savent faire tout cela. On écrit donc **une seule version générique** de chaque fonction, et elle marche pour `f32` **et** pour `Complex`.

## Le code ([main.rs](main.rs))

### 1. Le type `Complex`

C'est une `struct { re, im }` qui implémente les traits `Add`, `Sub`, `Mul`, `Div` et `Neg` de `std::ops`. Grâce à eux, on peut écrire `a * b + c` directement avec des complexes. `Display` affiche par exemple `3-1i`.

### 2. Le trait `Scalar`

Il décrit ce qu'un type doit savoir faire pour servir de coefficient K :

```rust
trait Scalar: Copy + Default + Display + Add + Sub + Mul + Div + Neg {
    fn zero() -> Self;
    fn one() -> Self;
    fn from_f32(x: f32) -> Self;
    fn modulus(self) -> f32;  // |x| ou |z|
    fn conj(self) -> Self;    // x pour un réel
    fn real(self) -> f32;
    fn mul_add(self, a: Self, b: Self) -> Self;
    fn is_zero(self) -> bool { self.modulus() < 1e-6 }  // implémentation par défaut
}
```

Il est implémenté pour `f32` et pour `Complex`. Ensuite, `impl<K: Scalar> Matrix<K> { ... }` contient **toutes** les opérations des exercices précédents.

### 3. Ce qui change vraiment avec les complexes

- **Produit scalaire hermitien :** `u·v = Σ uᵢ × conj(vᵢ)`. Sans le conjugué, `(i)·(i) = i² = −1` donnerait une « longueur au carré » négative ! Avec lui, `u·u = Σ |uᵢ|²` est toujours un réel ≥ 0.
- **Normes :** on utilise le module `|z|` à la place de la valeur absolue. Elles renvoient un **`f32`**, car une longueur est toujours réelle.
- **`angle_cos` :** `Re(u·v) / (‖u‖ ‖v‖)`, en gardant la partie réelle.
- **Pivot / test de nullité :** on compare `|z|` à un epsilon, puisqu'il n'existe pas d'ordre `<` sur les complexes.

### 4. Factorisation

`reduce()` fait l'échelonnement réduit **et** compte les pivots. On en déduit :

- `row_echelon()` = la matrice
- `rank()` = le nombre de pivots
- `inverse()` = `reduce()` appliqué à `[A | I]` : si `reduced[n-1][n-1] ≈ 0`, A a moins de n pivots, donc elle est singulière

## Exemples de sortie

```
a * b = 5+5i                    (1+2i)(3−i)
u·u   = 25+0i                   u = (3+4i, 0) → toujours réel
[[i,0],[0,i]]²  = -I            car i² = −1
det [[i,1],[1,i]] = -2+0i       i·i − 1·1
inverse         = [[-0.5i, 0.5], [0.5, -0.5i]]
A × A⁻¹         = I             ✔
```

La fin du programme montre que **le même code générique** donne toujours `det = -174` et `rank = 3` sur la matrice réelle de ex11.
