pub const EPS: f64 = 1e-6;

#[derive(Clone, Debug, PartialEq)]
pub struct Matrix {
    pub rows: usize,
    pub cols: usize,
    pub data: Vec<f64>,
}
#[derive(Clone, Debug, PartialEq)]
pub enum NonHomogenSolution {
    Unique(Vec<f64>),
    Infinite,
    Inconsistent,
}
#[derive(Clone, Debug, PartialEq)]
pub enum HomogenSolution {
    TrivialOnly,
    NonTrivial(Vec<f64>),
}

impl Matrix {
    pub fn new(rows: usize, cols: usize, data: Vec<f64>) -> Self {
        assert_eq!(rows.checked_mul(cols), Some(data.len()));
        Self { rows, cols, data }
    }
    pub fn get(&self, row: usize, col: usize) -> f64 {
        assert!(row < self.rows && col < self.cols);
        self.data[row * self.cols + col]
    }
    pub fn set(&mut self, row: usize, col: usize, value: f64) {
        assert!(row < self.rows && col < self.cols);
        self.data[row * self.cols + col] = value;
    }
    pub fn multiply(&self, _rhs: &Matrix) -> Option<Matrix> {
        todo!("Periksa dimensi dan hitung hasil perkalian matriks.")
    }
    pub fn transpose(&self) -> Matrix {
        todo!("Tukarkan baris dengan kolom.")
    }
    pub fn det_obe(&self) -> Option<f64> {
        //todo!("Gunakan OBE dan perhitungkan pertukaran baris.")
        if self.rows != self.cols {
            return None;
        }

        let n = self.rows;
        let mut a = self.data.clone();
        let mut sign = 1.0;

        for col in 0..n {
            let mut pivot = col;

            for row in (col + 1)..n {
                if a[row * n + col].abs() > a[pivot * n + col].abs() {
                    pivot = row;
                }
            }

            if a[pivot * n + col].abs() <= EPS {
                return Some(0.0);
            }

            if pivot != col {
                for j in 0..n {
                    a.swap(col * n + j, pivot * n + j);
                }
                sign *= -1.0;
            }

            let pivot_value = a[col * n + col];

            for row in (col + 1)..n {
                let factor = a[row * n + col] / pivot_value;

                for j in col..n {
                    a[row * n + j] -= factor * a[col * n + j];
                }
            }
        }

        let mut det = sign;

        for i in 0..n {
            det *= a[i * n + i];
        }

        Some(det)
    }
    pub fn inverse_gauss_jordan(&self) -> Option<Matrix> {
        //todo!("Gunakan eliminasi Gauss-Jordan. Periksa singularitas.")
        if self.rows != self.cols {
            return None;
        }

        let n = self.rows;
        let mut a = vec![0.0; n * 2 * n];

        // Membentuk matriks augmented [A | I]
        for i in 0..n {
            for j in 0..n {
                a[i * (2 * n) + j] = self.get(i, j);
            }

            a[i * (2 * n) + n + i] = 1.0;
        }

        // Eliminasi Gauss-Jordan
        for col in 0..n {
            let mut pivot = col;

            for row in (col + 1)..n {
                if a[row * (2 * n) + col].abs()
                    > a[pivot * (2 * n) + col].abs()
                {
                    pivot = row;
                }
            }

            if a[pivot * (2 * n) + col].abs() <= EPS {
                return None;
            }

            if pivot != col {
                for j in 0..(2 * n) {
                    a.swap(
                        col * (2 * n) + j,
                        pivot * (2 * n) + j,
                    );
                }
            }

            let pivot_value = a[col * (2 * n) + col];

            for j in 0..(2 * n) {
                a[col * (2 * n) + j] /= pivot_value;
            }

            for row in 0..n {
                if row != col {
                    let factor = a[row * (2 * n) + col];

                    for j in 0..(2 * n) {
                        a[row * (2 * n) + j] -=
                            factor * a[col * (2 * n) + j];
                    }
                }
            }
        }

        // Mengambil bagian kanan sebagai invers
        let mut result = Vec::with_capacity(n * n);

        for i in 0..n {
            for j in 0..n {
                result.push(a[i * (2 * n) + n + j]);
            }
        }

        Some(Matrix::new(n, n, result))
    }
    pub fn rank_and_nullity(&self) -> (usize, usize) {
        //todo!("Tentukan rank dan dimensi kernel.")
        let rows = self.rows;
        let cols = self.cols;
        let mut a = self.data.clone();

        let mut rank = 0;
        let mut pivot_row = 0;

        for col in 0..cols {
            if pivot_row >= rows {
                break;
            }

            let mut pivot = pivot_row;

            for row in (pivot_row + 1)..rows {
                if a[row * cols + col].abs() > a[pivot * cols + col].abs() {
                    pivot = row;
                }
            }

            if a[pivot * cols + col].abs() <= EPS {
                continue;
            }

            for j in 0..cols {
                a.swap(
                    pivot_row * cols + j,
                    pivot * cols + j,
                );
            }

            let pivot_value = a[pivot_row * cols + col];

            for j in col..cols {
                a[pivot_row * cols + j] /= pivot_value;
            }

            for row in (pivot_row + 1)..rows {
                let factor = a[row * cols + col];

                for j in col..cols {
                    a[row * cols + j] -=
                        factor * a[pivot_row * cols + j];
                }
            }

            rank += 1;
            pivot_row += 1;
        }

        let nullity = cols - rank;

        (rank, nullity)
    }
}

pub fn solve_spl_non_homogen(_a: &Matrix, _b: &[f64]) -> NonHomogenSolution {
    todo!("Bedakan solusi unik, tak hingga, dan sistem tidak konsisten.")
}
pub fn solve_spl_homogen(_a: &Matrix) -> HomogenSolution {
    todo!("Jika ada variabel bebas, kembalikan satu vektor kernel bukan nol.")
}
pub fn cross_product_3d(_a: [f64; 3], _b: [f64; 3]) -> [f64; 3] {
    todo!("Hitung hasil kali silang dengan kaidah tangan kanan.")
}

#[cfg(test)]
mod tests;
