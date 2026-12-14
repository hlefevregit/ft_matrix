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

fn show(label: &str, u: &Matrix<f32>) {
    let t = u.transpose();
    println!("=== {} ===", label);
    println!("Avant ({}x{}) :", u.matrix.len(), u.matrix[0].len());
    print!("{}", u);
    println!("Après ({}x{}) :", t.matrix.len(), t.matrix[0].len());
    print!("{}", t);
    println!();
}

fn main() {
    show("2x3 -> 3x2", &Matrix::from([[1., 2., 3.], [4., 5., 6.]]));
    show("3x2 -> 2x3", &Matrix::from([[1., 2.], [3., 4.], [5., 6.]]));
    show("carrée 2x2", &Matrix::from([[1., 2.], [3., 4.]]));
    show("identité 3x3", &Matrix::from([[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]]));
    show("symétrique 3x3", &Matrix::from([[1., 7., 3.], [7., 4., -5.], [3., -5., 6.]]));
    show("ligne 1x3 -> colonne 3x1", &Matrix::from([[1., 2., 3.]]));
    show("colonne 3x1 -> ligne 1x3", &Matrix::from([[1.], [2.], [3.]]));
    show("1x1", &Matrix::from([[42.]]));

    // Double transposition : on doit retrouver l'original
    let u = Matrix::from([[1., 2., 3.], [4., 5., 6.]]);
    println!("=== double transposition ===");
    println!("Original :");
    print!("{}", u);
    println!("Transposée :");
    print!("{}", u.transpose());
    println!("Transposée de la transposée (doit égaler l'original) :");
    print!("{}", u.transpose().transpose());
}