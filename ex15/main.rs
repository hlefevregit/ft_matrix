// ============================================================================
// ex15 — Bonus : espaces vectoriels complexes
//
// Idée : tout ce qu'on a codé (ex00 → ex13) n'utilise que +, -, ×, ÷ et
// « est-ce que c'est zéro ? ». Les nombres complexes savent faire tout ça.
// Donc si on écrit les fonctions de façon GÉNÉRIQUE sur un trait `Scalar`,
// elles marchent à la fois pour f32 et pour Complex, sans rien dupliquer.
//
// Les seules vraies différences avec les réels :
//   - |z| (module) remplace |x| (valeur absolue) : |a + bi| = sqrt(a² + b²)
//   - produit scalaire « hermitien » : u·v = Σ u_i × conj(v_i)
//     -> ainsi u·u = Σ |u_i|² est un réel positif, et ||u|| = sqrt(u·u).
//   - cos(angle) = Re(u·v) / (||u|| ||v||)  (on garde la partie réelle)
//   - les normes renvoient toujours un f32 (une longueur est un réel).
// ============================================================================

use std::fmt;
use std::ops::{Add, Div, Mul, Neg, Sub};

// ---------------------------------------------------------------------------
// Le type Complex
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Default, PartialEq)]
struct Complex {
	re: f32,
	im: f32,
}

fn c(re: f32, im: f32) -> Complex {
	Complex { re, im }
}

impl Add for Complex {
	type Output = Complex;
	fn add(self, o: Complex) -> Complex {
		c(self.re + o.re, self.im + o.im)
	}
}

impl Sub for Complex {
	type Output = Complex;
	fn sub(self, o: Complex) -> Complex {
		c(self.re - o.re, self.im - o.im)
	}
}

// (a + bi)(c + di) = (ac - bd) + (ad + bc)i     (car i² = -1)
impl Mul for Complex {
	type Output = Complex;
	fn mul(self, o: Complex) -> Complex {
		c(
			self.re.mul_add(o.re, -self.im * o.im),
			self.re.mul_add(o.im, self.im * o.re),
		)
	}
}

// z / w = z × conj(w) / |w|²   (on multiplie en haut et en bas par conj(w)
// pour rendre le dénominateur réel)
impl Div for Complex {
	type Output = Complex;
	fn div(self, o: Complex) -> Complex {
		let d = o.re * o.re + o.im * o.im;
		let n = self * c(o.re, -o.im);
		c(n.re / d, n.im / d)
	}
}

impl Neg for Complex {
	type Output = Complex;
	fn neg(self) -> Complex {
		c(-self.re, -self.im)
	}
}

impl fmt::Display for Complex {
	fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
		if self.im < 0. {
			write!(f, "{}-{}i", self.re, -self.im)
		} else {
			write!(f, "{}+{}i", self.re, self.im)
		}
	}
}

// ---------------------------------------------------------------------------
// Le trait Scalar : ce qu'un « corps » K doit savoir faire
// ---------------------------------------------------------------------------

trait Scalar:
	Copy
	+ Default
	+ fmt::Display
	+ Add<Output = Self>
	+ Sub<Output = Self>
	+ Mul<Output = Self>
	+ Div<Output = Self>
	+ Neg<Output = Self>
{
	fn zero() -> Self;
	fn one() -> Self;
	fn from_f32(x: f32) -> Self;
	fn modulus(self) -> f32; // |x| pour un réel, |z| pour un complexe
	fn conj(self) -> Self; // conjugué (identité pour un réel)
	fn real(self) -> f32; // partie réelle
	fn mul_add(self, a: Self, b: Self) -> Self; // self * a + b

	fn is_zero(self) -> bool {
		self.modulus() < 1e-6
	}
}

impl Scalar for f32 {
	fn zero() -> f32 { 0. }
	fn one() -> f32 { 1. }
	fn from_f32(x: f32) -> f32 { x }
	fn modulus(self) -> f32 { if self < 0. { -self } else { self } }
	fn conj(self) -> f32 { self }
	fn real(self) -> f32 { self }
	fn mul_add(self, a: f32, b: f32) -> f32 { f32::mul_add(self, a, b) }
}

impl Scalar for Complex {
	fn zero() -> Complex { c(0., 0.) }
	fn one() -> Complex { c(1., 0.) }
	fn from_f32(x: f32) -> Complex { c(x, 0.) }
	fn modulus(self) -> f32 { (self.re * self.re + self.im * self.im).sqrt() }
	fn conj(self) -> Complex { c(self.re, -self.im) }
	fn real(self) -> f32 { self.re }
	fn mul_add(self, a: Complex, b: Complex) -> Complex { self * a + b }
}

// ---------------------------------------------------------------------------
// Vector<K> et Matrix<K> génériques
// ---------------------------------------------------------------------------

#[derive(Clone)]
struct Vector<K> {
	vec: Vec<K>,
}

#[derive(Clone)]
struct Matrix<K> {
	matrix: Vec<Vec<K>>,
}

impl<K: Clone, const N: usize> From<[K; N]> for Vector<K> {
	fn from(arr: [K; N]) -> Self {
		Vector { vec: arr.to_vec() }
	}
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

impl<K: fmt::Display> fmt::Display for Vector<K> {
	fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
		for x in self.vec.iter() {
			write!(f, "[{}]\n", x)?;
		}
		Ok(())
	}
}

impl<K: fmt::Display> fmt::Display for Matrix<K> {
	fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
		for row in self.matrix.iter() {
			write!(f, "[")?;
			for (j, x) in row.iter().enumerate() {
				if j > 0 {
					write!(f, ", ")?;
				}
				write!(f, "{}", x)?;
			}
			write!(f, "]\n")?;
		}
		Ok(())
	}
}

// ----- ex00, ex03, ex04 : opérations sur les vecteurs -----------------------

impl<K: Scalar> Vector<K> {
	fn add(&mut self, v: &Vector<K>) {
		for i in 0..self.vec.len() {
			self.vec[i] = self.vec[i] + v.vec[i];
		}
	}
	fn sub(&mut self, v: &Vector<K>) {
		for i in 0..self.vec.len() {
			self.vec[i] = self.vec[i] - v.vec[i];
		}
	}
	fn scl(&mut self, a: K) {
		for i in 0..self.vec.len() {
			self.vec[i] = self.vec[i] * a;
		}
	}

	// Produit scalaire hermitien : Σ u_i × conj(v_i)
	fn dot(&self, v: &Vector<K>) -> K {
		let mut acc = K::zero();
		for i in 0..self.vec.len() {
			acc = self.vec[i].mul_add(v.vec[i].conj(), acc);
		}
		acc
	}

	fn norm_1(&self) -> f32 {
		let mut res = 0.;
		for x in self.vec.iter() {
			res += x.modulus();
		}
		res
	}
	fn norm(&self) -> f32 {
		// Σ |x|² : pour un complexe c'est re² + im², toujours >= 0
		let mut res: f32 = 0.;
		for x in self.vec.iter() {
			let m = x.modulus();
			res = m.mul_add(m, res);
		}
		res.sqrt()
	}
	fn norm_inf(&self) -> f32 {
		let mut res = 0.;
		for x in self.vec.iter() {
			if x.modulus() > res {
				res = x.modulus();
			}
		}
		res
	}
}

// ----- ex01 ------------------------------------------------------------------
fn linear_combination<K: Scalar>(u: &[Vector<K>], coefs: &[K]) -> Vector<K> {
	let mut res = Vector { vec: vec![K::zero(); u[0].vec.len()] };
	for idx in 0..u[0].vec.len() {
		for i in 0..coefs.len() {
			res.vec[idx] = coefs[i].mul_add(u[i].vec[idx], res.vec[idx]);
		}
	}
	res
}

// ----- ex02 (version vecteur) -----------------------------------------------
fn lerp<K: Scalar>(u: &Vector<K>, v: &Vector<K>, t: f32) -> Vector<K> {
	linear_combination(&[u.clone(), v.clone()], &[K::from_f32(1. - t), K::from_f32(t)])
}

// ----- ex05 ------------------------------------------------------------------
fn angle_cos<K: Scalar>(u: &Vector<K>, v: &Vector<K>) -> f32 {
	u.dot(v).real() / (u.norm() * v.norm())
}

// ----- ex06 ------------------------------------------------------------------
fn cross_product<K: Scalar>(u: &Vector<K>, v: &Vector<K>) -> Vector<K> {
	let (a, b) = (&u.vec, &v.vec);
	Vector {
		vec: vec![
			a[1] * b[2] - a[2] * b[1],
			a[2] * b[0] - a[0] * b[2],
			a[0] * b[1] - a[1] * b[0],
		],
	}
}

// ----- ex07 → ex13 : opérations sur les matrices ----------------------------

impl<K: Scalar> Matrix<K> {
	fn mul_vec(&self, v: &Vector<K>) -> Vector<K> {
		let mut res = Vec::new();
		for row in self.matrix.iter() {
			let mut acc = K::zero();
			for k in 0..v.vec.len() {
				acc = row[k].mul_add(v.vec[k], acc);
			}
			res.push(acc);
		}
		Vector { vec: res }
	}

	fn mul_mat(&self, m: &Matrix<K>) -> Matrix<K> {
		let mut res = Vec::new();
		for i in 0..self.matrix.len() {
			let mut line = Vec::new();
			for j in 0..m.matrix[0].len() {
				let mut acc = K::zero();
				for k in 0..m.matrix.len() {
					acc = self.matrix[i][k].mul_add(m.matrix[k][j], acc);
				}
				line.push(acc);
			}
			res.push(line);
		}
		Matrix { matrix: res }
	}

	fn trace(&self) -> K {
		let mut res = K::zero();
		for i in 0..self.matrix.len() {
			res = res + self.matrix[i][i];
		}
		res
	}

	fn transpose(&self) -> Matrix<K> {
		let mut res = Vec::new();
		for j in 0..self.matrix[0].len() {
			let mut line = Vec::new();
			for i in 0..self.matrix.len() {
				line.push(self.matrix[i][j]);
			}
			res.push(line);
		}
		Matrix { matrix: res }
	}

	// Échelonnement réduit (même algo que ex10). Renvoie aussi le nombre de
	// pivots, ce qui donne le rang gratuitement.
	fn reduce(&self) -> (Matrix<K>, usize) {
		let mut m = self.matrix.clone();
		let rows = m.len();
		let cols = m[0].len();
		let mut r = 0;
		for col in 0..cols {
			if r == rows {
				break;
			}
			let mut p = r;
			while p < rows && m[p][col].is_zero() {
				p += 1;
			}
			if p == rows {
				continue;
			}
			m.swap(p, r);
			let pivot = m[r][col];
			for j in 0..cols {
				m[r][j] = m[r][j] / pivot;
			}
			let pivot_row = m[r].clone();
			for i in 0..rows {
				if i != r {
					let factor = m[i][col];
					for j in 0..cols {
						m[i][j] = (-factor).mul_add(pivot_row[j], m[i][j]);
					}
				}
			}
			r += 1;
		}
		(Matrix { matrix: m }, r)
	}

	fn row_echelon(&self) -> Matrix<K> {
		self.reduce().0
	}

	fn rank(&self) -> usize {
		self.reduce().1
	}

	// Même algo que ex11 : triangulation + produit de la diagonale.
	fn determinant(&self) -> K {
		let n = self.matrix.len();
		let mut m = self.matrix.clone();
		let mut det = K::one();
		for col in 0..n {
			let mut p = col;
			for i in (col + 1)..n {
				if m[i][col].modulus() > m[p][col].modulus() {
					p = i;
				}
			}
			if m[p][col].is_zero() {
				return K::zero();
			}
			if p != col {
				m.swap(p, col);
				det = -det;
			}
			let pivot = m[col][col];
			det = det * pivot;
			for i in (col + 1)..n {
				let factor = m[i][col] / pivot;
				for j in col..n {
					m[i][j] = (-factor).mul_add(m[col][j], m[i][j]);
				}
			}
		}
		det
	}

	// Même algo que ex12 : Gauss-Jordan sur [ A | I ].
	fn inverse(&self) -> Result<Matrix<K>, String> {
		let n = self.matrix.len();
		let mut aug: Vec<Vec<K>> = Vec::new();
		for i in 0..n {
			let mut line = self.matrix[i].clone();
			for j in 0..n {
				line.push(if i == j { K::one() } else { K::zero() });
			}
			aug.push(line);
		}
		let (reduced, _) = Matrix { matrix: aug }.reduce();
		// Si A est inversible, la partie gauche est devenue l'identité.
		// Sinon, A a moins de n pivots : sa dernière ligne (partie gauche)
		// est entièrement nulle, donc reduced[n-1][n-1] vaut 0.
		if reduced.matrix[n - 1][n - 1].is_zero() {
			return Err(String::from("matrice singulière"));
		}
		let res = reduced.matrix.iter().map(|row| row[n..].to_vec()).collect();
		Ok(Matrix { matrix: res })
	}
}

// ---------------------------------------------------------------------------

fn main() {
	println!("===== Opérations sur les complexes =====");
	let a = c(1., 2.);
	let b = c(3., -1.);
	println!("a = {}, b = {}", a, b);
	println!("a + b = {}", a + b); // 4+1i
	println!("a - b = {}", a - b); // -2+3i
	println!("a * b = {}", a * b); // (3+2) + (-1+6)i = 5+5i
	println!("a / b = {}", a / b); // 0.1+0.7i
	println!("|3+4i| = {}", c(3., 4.).modulus()); // 5

	println!("\n===== ex00 : add / sub / scl =====");
	let mut u = Vector::from([c(1., 1.), c(2., 0.)]);
	let v = Vector::from([c(0., 1.), c(-1., 3.)]);
	u.add(&v);
	print!("{}", u); // [1+2i] [1+3i]
	u.sub(&v);
	print!("{}", u); // [1+1i] [2+0i]
	u.scl(c(0., 1.)); // multiplier par i = rotation de 90°
	print!("{}", u); // [-1+1i] [0+2i]

	println!("\n===== ex01 : combinaison linéaire =====");
	let e1 = Vector::from([c(1., 0.), c(0., 0.)]);
	let e2 = Vector::from([c(0., 0.), c(1., 0.)]);
	print!("{}", linear_combination(&[e1, e2], &[c(2., 1.), c(0., -3.)]));
	// [2+1i] [0-3i]

	println!("\n===== ex02 : lerp =====");
	let u = Vector::from([c(0., 0.), c(2., 2.)]);
	let v = Vector::from([c(2., 4.), c(0., 0.)]);
	print!("{}", lerp(&u, &v, 0.5)); // [1+2i] [1+1i]

	println!("\n===== ex03 / ex04 : produit scalaire et normes =====");
	let u = Vector::from([c(3., 4.), c(0., 0.)]);
	println!("u·u = {}", u.dot(&u)); // 25+0i (réel !)
	let u = Vector::from([c(1., 1.), c(0., 2.)]);
	println!("norm_1 = {}", u.norm_1()); // sqrt(2) + 2 = 3.4142137
	println!("norm   = {}", u.norm()); // sqrt(2 + 4) = 2.4494898
	println!("norm_inf = {}", u.norm_inf()); // 2

	println!("\n===== ex05 : angle_cos =====");
	let u = Vector::from([c(1., 0.), c(0., 0.)]);
	let v = Vector::from([c(2., 0.), c(0., 0.)]);
	println!("{}", angle_cos(&u, &v)); // 1
	let v = Vector::from([c(0., 0.), c(1., 0.)]);
	println!("{}", angle_cos(&u, &v)); // 0

	println!("\n===== ex06 : produit vectoriel =====");
	let u = Vector::from([c(0., 0.), c(0., 0.), c(1., 0.)]);
	let v = Vector::from([c(0., 1.), c(0., 0.), c(0., 0.)]);
	print!("{}", cross_product(&u, &v)); // [0+0i] [0+1i] [0+0i]

	println!("\n===== ex07 : mul_vec / mul_mat =====");
	let m = Matrix::from([[c(0., 1.), c(0., 0.)], [c(0., 0.), c(0., 1.)]]); // i × I
	let v = Vector::from([c(1., 0.), c(0., 1.)]);
	print!("{}", m.mul_vec(&v)); // [0+1i] [-1+0i]
	print!("{}", m.mul_mat(&m)); // i² × I = -I : [-1+0i, 0+0i] [0+0i, -1+0i]

	println!("\n===== ex08 / ex09 : trace et transposée =====");
	let m = Matrix::from([[c(1., 1.), c(2., 0.)], [c(3., 0.), c(4., -1.)]]);
	println!("trace = {}", m.trace()); // 5+0i
	print!("{}", m.transpose()); // [1+1i, 3+0i] [2+0i, 4-1i]

	println!("\n===== ex10 : row_echelon =====");
	let m = Matrix::from([[c(0., 1.), c(1., 0.)], [c(1., 0.), c(0., 1.)]]);
	print!("{}", m.row_echelon());
	// [[i, 1], [1, i]] : det = i·i - 1 = -2 ≠ 0  -> identité

	println!("\n===== ex11 : déterminant =====");
	println!("{}", m.determinant()); // -2+0i
	let m2 = Matrix::from([[c(1., 1.), c(2., 2.)], [c(1., 0.), c(2., 0.)]]);
	println!("{}", m2.determinant()); // 0 (colonne 2 = 2 × colonne 1)

	println!("\n===== ex12 : inverse =====");
	match m.inverse() {
		Ok(inv) => {
			print!("{}", inv); // [-0.5i, 0.5] [0.5, -0.5i]
			println!("vérification A × A⁻¹ :");
			print!("{}", m.mul_mat(&inv)); // identité
		}
		Err(e) => println!("Erreur : {}", e),
	}
	match m2.inverse() {
		Ok(inv) => print!("{}", inv),
		Err(e) => println!("m2 -> Erreur : {}", e),
	}

	println!("\n===== ex13 : rang =====");
	println!("{}", m.rank()); // 2
	println!("{}", m2.rank()); // 1

	println!("\n===== Le même code marche toujours en réel (f32) =====");
	let r = Matrix::from([[8., 5., -2.], [4., 7., 20.], [7., 6., 1.]]);
	println!("det = {}", r.determinant()); // -174
	println!("rank = {}", r.rank()); // 3
}
