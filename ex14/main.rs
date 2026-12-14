// ============================================================================
// ex14 — Matrice de projection (perspective)
//
// But : construire la matrice 4×4 qui transforme un point 3D (x, y, z, 1)
// de l'espace « caméra » en coordonnées « clip » (homogènes). Ensuite le GPU
// divise x, y, z par w (division perspective) : plus un objet est loin,
// plus w est grand, donc plus il apparaît petit à l'écran.
//
// Paramètres :
//   fov   : angle de vision VERTICAL, en radians
//   ratio : largeur / hauteur de la fenêtre
//   near  : distance du plan de coupe proche (> 0)
//   far   : distance du plan de coupe lointain (> near)
//
// Convention OpenGL (repère main droite, la caméra regarde vers -z,
// profondeur ramenée dans [-1, 1]) :
//
//        f = 1 / tan(fov / 2)
//
//      [ f/ratio  0         0                      0                 ]
//      [ 0        f         0                      0                 ]
//      [ 0        0   -(far+near)/(far-near)  -2·far·near/(far-near) ]
//      [ 0        0        -1                      0                 ]
//
//   - lignes 1 et 2 : on « zoome » selon le fov (petit fov = gros zoom) et on
//     corrige l'étirement horizontal avec le ratio.
//   - ligne 3 : envoie z = -near sur -1 et z = -far sur +1 après division.
//   - ligne 4 : w' = -z  -> c'est ELLE qui crée l'effet de perspective.
//
// Le programme écrit la matrice dans le fichier `proj`, au format attendu par
// le visualiseur fourni avec le sujet : 4 lignes de 4 valeurs séparées par
// ", ", en ordre COLONNE-MAJEUR (comme OpenGL), c'est-à-dire que chaque ligne
// du fichier est une colonne de la matrice ci-dessus.
// ============================================================================

use std::fs::File;
use std::io::Write;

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
	// Repris de ex09 : sert à passer en ordre colonne-majeur.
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

fn projection(fov: f32, ratio: f32, near: f32, far: f32) -> Matrix<f32> {
	let f = 1. / (fov / 2.).tan();
	let depth = far - near;

	Matrix::from([
		[f / ratio, 0., 0., 0.],
		[0., f, 0., 0.],
		[0., 0., -(far + near) / depth, -2. * far * near / depth],
		[0., 0., -1., 0.],
	])
}

// Écrit la matrice dans un fichier, une ligne par ligne de `m`, valeurs
// séparées par ", ".
fn write_proj(path: &str, m: &Matrix<f32>) -> std::io::Result<()> {
	let mut file = File::create(path)?;
	for row in m.matrix.iter() {
		let line: Vec<String> = row.iter().map(|x| x.to_string()).collect();
		writeln!(file, "{}", line.join(", "))?;
	}
	Ok(())
}

fn main() {
	// fov 90° (= PI/2 radians), fenêtre 16:9, near = 1, far = 100
	let fov = std::f32::consts::FRAC_PI_2;
	let ratio = 16. / 9.;
	let p = projection(fov, ratio, 1., 100.);

	println!("Matrice de projection (ordre mathématique, ligne par ligne) :");
	print!("{}", p);

	// Le visualiseur attend l'ordre colonne-majeur -> on transpose.
	let column_major = p.transpose();
	println!("\nContenu écrit dans `proj` (colonne-majeur) :");
	print!("{}", column_major);

	match write_proj("proj", &column_major) {
		Ok(()) => println!("\nFichier `proj` écrit."),
		Err(e) => eprintln!("Erreur d'écriture : {}", e),
	}

	// Vérification : un point sur le plan near (z = -1) doit avoir une
	// profondeur NDC de -1, un point sur le plan far (z = -100) une de +1.
	for z in [-1f32, -100.] {
		let clip_z = p.matrix[2][2] * z + p.matrix[2][3];
		let clip_w = p.matrix[3][2] * z;
		println!("z = {:>6} -> profondeur NDC = {}", z, clip_z / clip_w);
	}
}
