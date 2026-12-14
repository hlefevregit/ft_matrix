# Exercice 14 — Matrice de projection

En 3D, la carte graphique doit transformer des points de l'espace en pixels sur un écran plat. La **matrice de projection perspective** fait la partie mathématique de ce travail : les objets lointains doivent apparaître plus petits.

## Les paramètres

```
fn projection(fov: f32, ratio: f32, near: f32, far: f32) -> Matrix<f32>
```

| Paramètre | Sens |
|-----------|------|
| `fov`   | angle de vision vertical, **en radians**. Grand fov = grand angle, petit fov = zoom. |
| `ratio` | largeur / hauteur de la fenêtre (16/9…) |
| `near`  | distance du plan de coupe proche (> 0) |
| `far`   | distance du plan de coupe lointain |

Seul ce qui se trouve entre `near` et `far`, dans le cône de vision, est affiché. Cette zone s'appelle le *frustum*.

## La matrice (convention OpenGL)

Avec `f = 1 / tan(fov / 2)` :

```
[ f/ratio   0        0                        0                  ]
[ 0         f        0                        0                  ]
[ 0         0   -(far+near)/(far-near)   -2·far·near/(far-near)  ]
[ 0         0       -1                        0                  ]
```

Ligne par ligne :

- **Lignes 1-2 (x, y) :** `f` grossit l'image si le fov est petit. `tan(fov/2)` est la demi-hauteur visible à distance 1, donc diviser par cette valeur ramène le bord du champ de vision à ±1. On divise aussi x par `ratio` pour que l'image ne soit pas étirée horizontalement.
- **Ligne 4 (w) :** `w' = -z`. C'est **la ligne qui crée la perspective**. La carte graphique divise ensuite x, y et z par w. Un point deux fois plus loin a donc un w deux fois plus grand, et apparaît deux fois plus petit. Le signe `-` vient de la convention OpenGL : la caméra regarde vers −z.
- **Ligne 3 (profondeur) :** les coefficients sont choisis pour qu'après division par w, `z = -near` donne **−1** et `z = -far` donne **+1**. Le programme vérifie ces deux valeurs en fin d'exécution.

## Coordonnées homogènes : pourquoi 4×4 ?

Un point 3D s'écrit `(x, y, z, 1)`. La 4ᵉ coordonnée permet :

1. de représenter les **translations** comme une multiplication matricielle
2. d'encoder la **division perspective** (par w), qui n'est pas linéaire, avec une matrice

## Le fichier `proj`

Le sujet fournit un programme d'affichage qui lit la matrice dans un fichier `proj`. Le programme l'écrit avec 4 lignes de 4 nombres séparés par `", "`, en **ordre colonne-majeur** comme OpenGL : chaque ligne du fichier est une **colonne** de la matrice. C'est pourquoi le code appelle `transpose()` (repris de ex09) avant d'écrire.

```
0.5625, 0, 0, 0
0, 1, 0, 0
0, 0, -1.020202, -1
0, 0, -2.020202, 0
```

(fov = 90°, ratio 16/9, near 1, far 100)

> ⚠️ Vérifie dans **ton** sujet le format exact attendu par le visualiseur : l'ordre ligne ou colonne et la convention de profondeur, [-1, 1] ou [0, 1]. Si l'image apparaît « à l'envers » ou vide, retire le `transpose()` dans `main`.

## Lancer

```sh
rustc main.rs && ./main      # crée ./proj
```
