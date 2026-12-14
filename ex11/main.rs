// ============================================================================
// ex11 — Déterminant
//
// Méthode : élimination de Gauss (comme ex10), mais on ne normalise PAS les
// pivots. On transforme la matrice en matrice triangulaire supérieure, et :
//
//     det(triangulaire) = produit des éléments de la diagonale
//
// Les opérations sur les lignes ont un effet connu sur le déterminant :
//   - échanger deux lignes          -> det change de signe
//   - ajouter k × (une ligne) à une autre -> det INCHANGÉ
// On n'utilise que ces deux opérations, donc il suffit de compter les échanges.
//
// Complexité : O(n³) en temps, O(n²) en espace (copie de la matrice).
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

// Un flottant n'est jamais exactement 0 après des calculs : on tolère une marge.
fn is_zero(x: f32) -> bool {
	x < 1e-6 && x > -1e-6
}

impl Matrix<f32> {
	fn determinant(&self) -> f32 {
		let n = self.matrix.len();
		// Le déterminant n'existe que pour une matrice carrée.
		for row in self.matrix.iter() {
			if row.len() != n {
				panic!("determinant: la matrice doit être carrée");
			}
		}
		// Par convention, det de la matrice vide (0x0) = 1.
		if n == 0 {
			return 1.;
		}

		// On travaille sur une copie pour ne pas modifier self.
		let mut m = self.matrix.clone();
		let mut det: f32 = 1.;

		for c in 0..n {
			// 1) Chercher un pivot non nul dans la colonne c (à partir de la ligne c).
			//    On prend le plus grand en valeur absolue ("pivot partiel") :
			//    diviser par un grand nombre limite les erreurs d'arrondi.
			let mut p = c;
			for i in (c + 1)..n {
				if m[i][c].abs() > m[p][c].abs() {
					p = i;
				}
			}

			// 2) Aucun pivot : la colonne est nulle sous la diagonale.
			//    La matrice « écrase » une dimension -> det = 0.
			if is_zero(m[p][c]) {
				return 0.;
			}

			// 3) Si on échange deux lignes, le déterminant change de signe.
			if p != c {
				m.swap(p, c);
				det = -det;
			}

			// 4) Le pivot fait partie de la diagonale finale : on l'accumule.
			let pivot = m[c][c];
			det *= pivot;

			// 5) On annule tout ce qui est SOUS le pivot :
			//    ligne_i <- ligne_i - (m[i][c] / pivot) × ligne_c
			//    (opération qui ne change pas le déterminant)
			for i in (c + 1)..n {
				let factor = m[i][c] / pivot;
				for j in c..n {
					// mul_add(a, b) = self * a + b en une seule opération (fma),
					// plus précis et demandé par le sujet.
					m[i][j] = (-factor).mul_add(m[c][j], m[i][j]);
				}
			}
		}
		det
	}
}

fn main() {
	let u = Matrix::from([[1., -1.], [-1., 1.]]);
	println!("{}", u.determinant()); // 0

	let u = Matrix::from([[2., 0., 0.], [0., 2., 0.], [0., 0., 2.]]);
	println!("{}", u.determinant()); // 8

	let u = Matrix::from([[8., 5., -2.], [4., 7., 20.], [7., 6., 1.]]);
	println!("{}", u.determinant()); // -174

	let u = Matrix::from([
		[8., 5., -2., 4.],
		[4., 2.5, 20., 4.],
		[8., 5., 1., 4.],
		[28., -4., 17., 1.],
	]);
	println!("{}", u.determinant()); // 1032

	// Cas supplémentaires
	let u = Matrix::from([[3., 8.], [4., 6.]]);
	println!("{}", u.determinant()); // 3*6 - 8*4 = -14

	let u = Matrix::from([[0., 1.], [1., 0.]]);
	println!("{}", u.determinant()); // -1 (un échange de lignes)

	let u = Matrix::from([[42.]]);
	println!("{}", u.determinant()); // 42
}
