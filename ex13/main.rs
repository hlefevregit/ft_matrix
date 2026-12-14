// ============================================================================
// ex13 — Rang
//
// Le rang = nombre de lignes (ou colonnes) linéairement indépendantes
//         = nombre de pivots après échelonnement (ex10).
//
// Méthode : on réutilise exactement l'algorithme de row_echelon, mais au lieu
// de renvoyer la matrice, on compte combien de pivots on a trouvé (la
// variable r de ex10 vaut justement ce nombre à la fin de la boucle).
//
// Fonctionne pour des matrices non carrées.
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
	fn rank(&self) -> usize {
		let rows = self.matrix.len();
		if rows == 0 {
			return 0;
		}
		let cols = self.matrix[0].len();
		let mut m = self.matrix.clone();

		// r = ligne où placer le prochain pivot = nombre de pivots trouvés.
		let mut r = 0;

		for c in 0..cols {
			if r == rows {
				break; // plus de lignes disponibles : rang maximal atteint
			}

			// Chercher une ligne (à partir de r) avec un coefficient non nul
			// dans la colonne c.
			let mut p = r;
			while p < rows && is_zero(m[p][c]) {
				p += 1;
			}
			if p == rows {
				continue; // colonne « vide » : pas de pivot ici
			}
			m.swap(p, r);

			// Éliminer la colonne c dans les lignes en dessous.
			// (Pas besoin de normaliser ni d'éliminer au-dessus : on veut
			//  juste savoir combien de pivots existent.)
			for i in (r + 1)..rows {
				let factor = m[i][c] / m[r][c];
				for j in c..cols {
					m[i][j] = (-factor).mul_add(m[r][j], m[i][j]);
				}
			}
			r += 1;
		}
		r
	}
}

fn main() {
	let u = Matrix::from([[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]]);
	println!("{}", u.rank()); // 3

	let u = Matrix::from([[1., 2., 0., 0.], [2., 4., 0., 0.], [-1., 2., 1., 1.]]);
	println!("{}", u.rank()); // 2

	let u = Matrix::from([[8., 5., -2.], [4., 7., 20.], [7., 6., 1.], [21., 18., 7.]]);
	println!("{}", u.rank()); // 3

	// Cas supplémentaires
	let u = Matrix::from([[1., 2.], [2., 4.]]);
	println!("{}", u.rank()); // 1 (la 2e ligne = 2 × la 1re)

	let u = Matrix::from([[0., 0.], [0., 0.]]);
	println!("{}", u.rank()); // 0
}
