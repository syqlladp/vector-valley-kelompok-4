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
    pub fn multiply(&self, rhs: &Matrix) -> Option<Matrix> {
        // todo!("Periksa dimensi dan hitung hasil perkalian matriks.")
        // Periksa apakah jumlah kolom matriks kiri sama dengan jumlah baris matriks kanan.
        if self.cols != rhs.rows {
            return None;
        }

        let mut result = Matrix::new(
            self.rows,
            rhs.cols,
            vec![0.0; self.rows * rhs.cols],
        );

        // Menghitung perkalian matriks.
        for i in 0..self.rows {
            for j in 0..rhs.cols {
                let mut sum = 0.0;

                for k in 0..self.cols {
                    sum += self.get(i, k) * rhs.get(k, j);
                }

                result.set(i, j, sum);
            }
        }

        Some(result)
    }
    pub fn transpose(&self) -> Matrix {
        // todo!("Tukarkan baris dengan kolom.")
        let mut result = Matrix::new(
            self.cols,
            self.rows,
            vec![0.0; self.rows * self.cols],
        );

        for i in 0..self.rows {
            for j in 0..self.cols {
                result.set(j, i, self.get(i, j));
            }
        }

        result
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

pub fn solve_spl_non_homogen(a: &Matrix, b: &[f64]) -> NonHomogenSolution {
    //todo!("Bedakan solusi unik, tak hingga, dan sistem tidak konsisten.")
    let rows = a.rows;
    let cols = a.cols;

    if b.len() != rows {
        return NonHomogenSolution::Inconsistent;
    }

    // Membuat matriks augmented [A | b]
    let mut m: Vec<Vec<f64>> = vec![vec![0.0; cols + 1]; rows];

    for i in 0..rows {
        for j in 0..cols {
            m[i][j] = a.get(i, j);
        }
        m[i][cols] = b[i];
    }

    let mut pivot_row = 0;
    let mut pivot_cols = Vec::new();

    // Eliminasi Gauss
    for col in 0..cols {
        if pivot_row >= rows {
            break;
        }

        let mut pivot = pivot_row;

        for row in pivot_row..rows {
            if m[row][col].abs() > m[pivot][col].abs() {
                pivot = row;
            }
        }

        if m[pivot][col].abs() <= EPS {
            continue;
        }

        m.swap(pivot_row, pivot);

        let nilai_pivot = m[pivot_row][col];

        for row in (pivot_row + 1)..rows {
            let faktor = m[row][col] / nilai_pivot;

            for j in col..=cols {
                m[row][j] -= faktor * m[pivot_row][j];
            }
        }

        pivot_cols.push(col);
        pivot_row += 1;
    }

    // Memeriksa sistem tidak konsisten
    for row in 0..rows {
        let semua_nol = (0..cols).all(|j| m[row][j].abs() <= EPS);

        if semua_nol && m[row][cols].abs() > EPS {
            return NonHomogenSolution::Inconsistent;
        }
    }

    // Memeriksa variabel bebas
    if pivot_cols.len() < cols {
        return NonHomogenSolution::Infinite;
    }

    // Substitusi mundur untuk mendapatkan solusi
    let mut x = vec![0.0; cols];

    for i in (0..pivot_cols.len()).rev() {
        let col = pivot_cols[i];
        let mut hasil = m[i][cols];

        for j in (col + 1)..cols {
            hasil -= m[i][j] * x[j];
        }

        x[col] = hasil / m[i][col];
    }

    NonHomogenSolution::Unique(x)
}

pub fn solve_spl_homogen(a: &Matrix) -> HomogenSolution {
    //todo!("Jika ada variabel bebas, kembalikan satu vektor kernel bukan nol.")
    let rows = a.rows;
    let cols = a.cols;

    let mut m: Vec<Vec<f64>> = vec![vec![0.0; cols]; rows];

    for i in 0..rows {
        for j in 0..cols {
            m[i][j] = a.get(i, j);
        }
    }

    let mut pivot_row = 0;
    let mut pivot_cols = Vec::new();

    // Eliminasi Gauss
    for col in 0..cols {
        if pivot_row >= rows {
            break;
        }

        let mut pivot = pivot_row;

        for row in pivot_row..rows {
            if m[row][col].abs() > m[pivot][col].abs() {
                pivot = row;
            }
        }

        if m[pivot][col].abs() <= EPS {
            continue;
        }

        m.swap(pivot_row, pivot);

        let nilai_pivot = m[pivot_row][col];

        for row in (pivot_row + 1)..rows {
            let faktor = m[row][col] / nilai_pivot;

            for j in col..cols {
                m[row][j] -= faktor * m[pivot_row][j];
            }
        }

        pivot_cols.push(col);
        pivot_row += 1;
    }

    // Jika tidak ada variabel bebas
    if pivot_cols.len() == cols {
        return HomogenSolution::TrivialOnly;
    }

    // Memilih satu variabel bebas
    let mut x = vec![0.0; cols];
    let free_col = (0..cols)
        .find(|col| !pivot_cols.contains(col))
        .unwrap();

    x[free_col] = 1.0;

    // Substitusi mundur
    for i in (0..pivot_cols.len()).rev() {
        let col = pivot_cols[i];
        let mut hasil = 0.0;

        for j in (col + 1)..cols {
            hasil += m[i][j] * x[j];
        }

        x[col] = -hasil / m[i][col];
    }

    HomogenSolution::NonTrivial(x)
}

pub fn cross_product_3d(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    //todo!("Hitung hasil kali silang dengan kaidah tangan kanan.")
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

#[cfg(test)]
mod tests;
