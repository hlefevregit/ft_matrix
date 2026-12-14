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

impl<K: Copy + Default + AddAssign> Matrix<K> {
	fn trace(&self) -> K {
		let mut res = K::default();
		for i in 0..self.matrix.len() {
			res += self.matrix[i][i];
		}
		res
	}
}

fn main() {
	let u = Matrix::from([[1., 0.], [0., 1.]]);
	println!("{}", u.trace());   // 2

	let u = Matrix::from([[2., -5., 0.], [4., 3., 7.], [-2., 3., 4.]]);
	println!("{}", u.trace());   // 9

	let u = Matrix::from([[-2., -8., 4.], [1., -23., 4.], [0., 6., 4.]]);
	println!("{}", u.trace());   // -21
}