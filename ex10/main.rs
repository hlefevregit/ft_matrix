

use std::ops::{AddAssign, SubAssign, MulAssign};


trait MulAdd {
	fn mul_add(self, a: Self, b: Self) -> Self;
}

impl MulAdd for f32 {
	fn mul_add(self, a: f32, b: f32) -> f32 {
		f32::mul_add(self, a, b)
	}
}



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

impl<K: Copy> Matrix<K> {
	fn transpose(&self) -> Matrix<K> {
		let mut res: Vec<Vec<K>> = Vec::new();
		for j in 0..self.matrix[0].len() {
			let mut line: Vec<K> = Vec::new();
			for i in 0..self.matrix.len() {
				line.push(self.matrix[i][j]);
			}
			res.push(line);
		}
		Matrix { matrix: res }
	}
}

fn is_zero(x: f32) -> bool {
	x < 1e-6 && x > -1e-6
}

impl Matrix<f32> {
	fn row_echelon(&self) -> Matrix<f32> {
		let mut m = self.matrix.clone();
		let rows = m.len();
		let cols = m[0].len();
		let mut r = 0;

		for c in 0..cols {
			if r == rows {
				break;
			}

			let mut p = r;
			while p < rows && is_zero(m[p][c]) {
				p += 1;
			}

			if p == rows {
				continue;
			}

			m.swap(p, r);

			let pivot = m[r][c];
			for j in 0..cols {
				m[r][j] /= pivot;
			}

			let pivot_row = m[r].clone();
			for i in 0..rows {
				if i != r {
					let factor = m[i][c];
					for j in 0..cols {
						m[i][j] -= factor * pivot_row[j];
					}
				}
			}
			r += 1;
		}
		Matrix {matrix: m}
	}
}

fn show(label: &str, u: &Matrix<f32>) {
    println!("=== {} ===", label);
    println!("Avant :");
    print!("{}", u);
    println!("Après :");
    print!("{}", u.row_echelon());
    println!();
}

fn main() {
    show("identité (inchangée)",
        &Matrix::from([[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]]));
    // [1, 0, 0] [0, 1, 0] [0, 0, 1]

    show("2x2 inversible",
        &Matrix::from([[1., 2.], [3., 4.]]));
    // [1, 0] [0, 1]

    show("lignes proportionnelles (rang 1)",
        &Matrix::from([[1., 2.], [2., 4.]]));
    // [1, 2] [0, 0]

    show("échange de lignes nécessaire",
        &Matrix::from([[0., 1.], [1., 0.]]));
    // [1, 0] [0, 1]

    show("matrice nulle",
        &Matrix::from([[0., 0.], [0., 0.]]));
    // [0, 0] [0, 0]

    show("une seule ligne",
        &Matrix::from([[2., 4., 6.]]));
    // [1, 2, 3]

    show("colonne de zéros au début",
        &Matrix::from([[0., 0., 1.], [0., 0., 2.]]));
    // [0, 0, 1] [0, 0, 0]

    show("système de l'interlude (2x+3y=8, -7x+4y=2)",
        &Matrix::from([[2., 3., 8.], [-7., 4., 2.]]));
    // [1, 0, 0.8965517] [0, 1, 2.0689655]   (26/29 et 60/29)

    show("système 3x3 (solution x=2, y=3, z=-1)",
        &Matrix::from([[2., 1., -1., 8.], [-3., -1., 2., -11.], [-2., 1., 2., -3.]]));
    // [1, 0, 0, 2] [0, 1, 0, 3] [0, 0, 1, -1]

    show("exemple du sujet (3x5)",
        &Matrix::from([[8., 5., -2., 4., 28.], [4., 2.5, 20., 4., -4.], [8., 5., 1., 4., 17.]]));
    // [1, 0.625, 0, 0, -12.166667]
    // [0, 0, 1, 0, -3.6666667]
    // [0, 0, 0, 1, 29.5]
}