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

impl<K: Clone + Copy + MulAdd + Default> Vector<K> {
	fn dot(&self, v: &Vector<K>) -> K {
		let mut acc = K::default();
		for i in 0..self.vec.len() {
			acc = self.vec[i].mul_add(v.vec[i], acc);
		}
		acc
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

impl Vector<f32> {
	fn norm_1(&self) -> f32 {
		let mut res = 0.;
		for i in 0..self.vec.len() {
			let x = self.vec[i];
			res += if x < 0. {-x} else {x};
		}
		res
	}
	fn norm(&self) -> f32 {
		let mut res = 0.;
		for i in 0..self.vec.len() {
			res += self.vec[i].powf(2.);
		}
		res.powf(0.5)
	}

	fn norm_inf(&self) -> f32 {
		let mut res = 0.;
		for i in 0..self.vec.len() {
			let x = self.vec[i];
			let a = if x < 0. { -x } else { x };
			if a > res {res = a;}
		}
		res
	}

}

fn angle_cos(u: &Vector<f32>, v: &Vector<f32>) -> f32 {
    u.dot(v) / (u.norm() * v.norm())
}

fn main() {
    let u = Vector::from([1., 0.]);
	let v = Vector::from([1., 0.]);
	println!("{}", angle_cos(&u, &v));   // 1

	let u = Vector::from([1., 0.]);
	let v = Vector::from([0., 1.]);
	println!("{}", angle_cos(&u, &v));   // 0

	let u = Vector::from([-1., 1.]);
	let v = Vector::from([1., -1.]);
	println!("{}", angle_cos(&u, &v));   // -1

	let u = Vector::from([2., 1.]);
	let v = Vector::from([4., 2.]);
	println!("{}", angle_cos(&u, &v));   // 1

	let u = Vector::from([1., 2., 3.]);
	let v = Vector::from([4., 5., 6.]);
	println!("{}", angle_cos(&u, &v));   // 0.9746319
}