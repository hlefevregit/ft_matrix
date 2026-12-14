// ============================================================================
// ex12 — Matrice inverse
//
// Méthode : Gauss-Jordan sur la matrice « augmentée » [ A | I ].
//
//   On colle l'identité à droite de A, puis on applique à TOUTE la ligne
//   les opérations de ex10 (échange, division par le pivot, élimination)
//   jusqu'à ce que la partie gauche devienne l'identité :
//
//         [ A | I ]   --- opérations sur les lignes --->   [ I | A⁻¹ ]
//
//   Pourquoi ça marche ? Chaque opération sur les lignes revient à multiplier
//   à gauche par une matrice E. Si E_k ... E_1 × A = I, alors
//   E_k ... E_1 = A⁻¹, et c'est exactement ce que ces opérations ont fait
//   à la partie droite (qui valait I au départ).
//
//   Si à un moment on ne trouve pas de pivot, la matrice est singulière
//   (det = 0) : pas d'inverse -> on renvoie une erreur.
//
// Complexité : O(n³) en temps, O(n²) en espace.
// ============================================================================

struct Matrix<K> {
	matrix: Vec<Vec<K>>,
}

impl<K: Clone, const N: usize, const M: usize> From<[[K; N]; M]> for Matrix<K> {
	fn from(arr: [[K; N]; M]) -> Self {
		let mut rows: Vec<Vec<K>> = Vec::new();
		for i in 0..M {
			rows.push(arr[i].to_vec());
		}
		Matrix { matrix: rows }
	}
}

impl<K: std::fmt::Display> std::fmt::Display for Matrix<K> {
	fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
		for i in 0..self.matrix.len() {
			write!(f, "[")?;
			for j in 0..self.matrix[i].len() {
				if j > 0 {
					write!(f, ", ")?;
				}
				write!(f, "{}", self.matrix[i][j])?;
			}
			write!(f, "]\n")?;
		}
		Ok(())
	}
}

fn is_zero(x: f32) -> bool {
	x < 1e-6 && x > -1e-6
}

impl Matrix<f32> {
	fn inverse(&self) -> Result<Matrix<f32>, String> {
		let n = self.matrix.len();
		for row in self.matrix.iter() {
			if row.len() != n {
				return Err(String::from("la matrice n'est pas carrée"));
			}
		}

		// 1) Construire [ A | I ] : n lignes, 2n colonnes.
		let mut m: Vec<Vec<f32>> = Vec::new();
		for i in 0..n {
			let mut line = self.matrix[i].clone();
			for j in 0..n {
				line.push(if i == j { 1. } else { 0. });
			}
			m.push(line);
		}
		let width = 2 * n;

		for c in 0..n {
			// 2) Pivot partiel : le plus grand |m[i][c]| pour i >= c.
			let mut p = c;
			for i in (c + 1)..n {
				if m[i][c].abs() > m[p][c].abs() {
					p = i;
				}
			}
			if is_zero(m[p][c]) {
				return Err(String::from("la matrice est singulière (det = 0), pas d'inverse"));
			}
			m.swap(p, c);

			// 3) Rendre le pivot égal à 1 en divisant toute la ligne.
			let pivot = m[c][c];
			for j in 0..width {
				m[c][j] /= pivot;
			}

			// 4) Annuler la colonne c dans TOUTES les autres lignes
			//    (au-dessus ET en dessous : c'est la partie « Jordan »).
			let pivot_row = m[c].clone();
			for i in 0..n {
				if i != c {
					let factor = m[i][c];
					for j in 0..width {
						m[i][j] = (-factor).mul_add(pivot_row[j], m[i][j]);
					}
				}
			}
		}

		// 5) La partie gauche vaut I, la partie droite est A⁻¹ : on la découpe.
		let mut res: Vec<Vec<f32>> = Vec::new();
		for i in 0..n {
			res.push(m[i][n..width].to_vec());
		}
		Ok(Matrix { matrix: res })
	}
}

fn show(label: &str, u: &Matrix<f32>) {
	println!("=== {} ===", label);
	match u.inverse() {
		Ok(inv) => print!("{}", inv),
		Err(e) => println!("Erreur : {}", e),
	}
	println!();
}

fn main() {
	show("identité", &Matrix::from([[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]]));
	// [1, 0, 0] [0, 1, 0] [0, 0, 1]

	show("2 × identité", &Matrix::from([[2., 0., 0.], [0., 2., 0.], [0., 0., 2.]]));
	// [0.5, 0, 0] [0, 0.5, 0] [0, 0, 0.5]

	show("exemple du sujet", &Matrix::from([[8., 5., -2.], [4., 7., 20.], [7., 6., 1.]]));
	// [0.649425287, 0.097701149, -0.655172414]
	// [-0.781609195, -0.126436782, 0.965517241]
	// [0.143678161, 0.074712644, -0.206896552]

	show("échange de lignes nécessaire", &Matrix::from([[0., 1.], [1., 0.]]));
	// [0, 1] [1, 0]  (cette matrice est sa propre inverse)

	show("singulière (lignes proportionnelles)", &Matrix::from([[1., 2.], [2., 4.]]));
	// Erreur
}
