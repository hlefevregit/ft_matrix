// use std::ops::{AddAssign, SubAssign, MulAssign};

struct Vector<K> {
	vec: Vec<K>,
}

trait MulAdd {
	fn mul_add(self, a: Self, b: Self) -> Self;
}

impl MulAdd for f32 {
	fn mul_add(self, a: f32, b: f32) -> f32 {
		f32::mul_add(self, a, b)
	}
}

impl<K: Clone, const N: usize> From<[K; N]> for Vector<K> {
	fn from(arr: [K; N]) -> Self {
		Vector {vec: arr.to_vec()}
	}
}

impl<K: std::fmt::Display> std::fmt::Display for Vector<K> { 
	fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
		for i in self.vec.iter() {
			write!(f, "[{}]\n", i)?;
		}
		Ok(())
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

impl<K: Copy + Default + MulAdd> Matrix<K> {
	fn mul_vec(&self, v: &Vector<K>) -> Vector<K> {
		let mut res: Vec<K> = Vec::new();
		for i in 0..self.matrix.len() {
			let mut acc = K::default();
			for k in 0..v.vec.len() {
				acc = self.matrix[i][k].mul_add(v.vec[k], acc);
			}
			res.push(acc);
		}
		Vector {vec: res}
 	}
	fn mul_mat(&self, m: &Matrix<K>) -> Matrix<K> {
		let mut res: Vec<Vec<K>> = Vec::new();
		for i in 0..self.matrix.len() {
			let mut line: Vec<K> = Vec::new();
			for j in 0..m.matrix[0].len() {
				let mut acc = K::default();
				for k in 0..m.matrix.len() {
					acc = self.matrix[i][k].mul_add(m.matrix[k][j], acc);
				}
				line.push(acc);
			}
			res.push(line);
		}
		Matrix {matrix: res}
	}
}

fn main() {
	let u = Matrix::from([[2., -2.], [-2., 2.]]);
	let v = Vector::from([4., 2.]);
	println!("{}", u.mul_vec(&v));   // [4] puis [-4]

	let u = Matrix::from([[3., -5.], [6., 8.]]);
	let v = Matrix::from([[2., 1.], [4., 2.]]);
	println!("{}", u.mul_mat(&v));   // [-14, -7] puis [44, 22]

	let a = Matrix::from([[1., 2., 3.], [4., 5., 6.]]);       // 2x3
	let b = Matrix::from([[1., 0.], [0., 1.], [1., 1.]]);     // 3x2
	println!("{}", a.mul_mat(&b));   // [4, 5] puis [10, 11]
}