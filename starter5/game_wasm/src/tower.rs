pub const EPS: f64 = 1e-6;

pub type Mat2 = [[f64; 2]; 2];
pub type Vec3 = [f64; 3];

/// PROGRAM 8 (Minggu 10): Periksa syarat subruang pada sampel.
///
/// `in_set` adalah aturan keanggotaan himpunan bagian dari R^3.
/// Kembalikan `true` hanya jika ketiga syarat terpenuhi pada sampel:
/// 1. vektor nol anggota himpunan,
/// 2. untuk setiap pasangan sampel yang anggota, u + v juga anggota,
/// 3. untuk setiap skalar dan sampel yang anggota, k * u juga anggota.
///
/// Sampel yang bukan anggota diabaikan. Skalar `NaN` atau ±∞ membuat hasil `false`.
/// Hasil `true` hanya berlaku untuk sampel yang diperiksa.
pub fn is_subspace_under_samples(
    in_set: impl Fn(Vec3) -> bool,
    samples: &[Vec3],
    scalars: &[f64],
) -> bool {
    // todo!("Periksa vektor nol, kemudian penjumlahan dan perkalian skalar pada setiap sampel anggota.")
    let zero = [0.0, 0.0, 0.0];

    // Syarat 1: vektor nol harus termasuk himpunan.
    if !in_set(zero) {
        return false;
    }

    // Ambil sampel yang termasuk dalam himpunan.
    let members: Vec<Vec3> = samples
        .iter()
        .copied()
        .filter(|v| in_set(*v))
        .collect();

    // Syarat 2: tertutup terhadap penjumlahan.
    for &u in &members {
        for &v in &members {
            let sum = [
                u[0] + v[0],
                u[1] + v[1],
                u[2] + v[2],
            ];

            if !in_set(sum) {
                return false;
            }
        }
    }

    // Tolak semua skalar yang tidak finite.
    for &k in scalars {
        if !k.is_finite() {
            return false;
        }
    }

    // Syarat 3: tertutup terhadap perkalian skalar.
    for &v in &members {
        for &k in scalars {
            let result = [
                k * v[0],
                k * v[1],
                k * v[2],
            ];

            if !in_set(result) {
                return false;
            }
        }
    }

    true
}

/// PROGRAM 10 (Minggu 12): Ortogonalisasi dan normalisasi Gram-Schmidt di R^3.
///
/// Kembalikan `[e1, e2, e3]` yang ortonormal dan menjangkau ruang yang sama
/// dengan vektor input, dengan `e1` sejajar `v1` dan `span(e1, e2) = span(v1, v2)`.
/// Tanda tiap vektor basis bebas.
/// Kembalikan `None` jika ada residual yang normanya <= EPS atau ada masukan
/// yang tidak berhingga.
pub fn gram_schmidt_3d(_v1: Vec3, _v2: Vec3, _v3: Vec3) -> Option<[Vec3; 3]> {
    // todo!("Kurangi proyeksi pada basis yang sudah ortonormal, lalu normalisasi tiap vektor.")
    // Fungsi untuk menghitung dot product.
    fn dot(a: Vec3, b: Vec3) -> f64 {
        a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
    }

    // Fungsi untuk mengurangi dua vektor.
    fn subtract(a: Vec3, b: Vec3) -> Vec3 {
        [
            a[0] - b[0],
            a[1] - b[1],
            a[2] - b[2],
        ]
    }

    // Fungsi untuk mengalikan vektor dengan skalar.
    fn scale(v: Vec3, k: f64) -> Vec3 {
        [v[0] * k, v[1] * k, v[2] * k]
    }

    // Fungsi untuk normalisasi vektor.
    fn normalize(v: Vec3) -> Option<Vec3> {
        let norm = dot(v, v).sqrt();

        if !norm.is_finite() || norm <= EPS {
            return None;
        }

        Some(scale(v, 1.0 / norm))
    }

    // Periksa apakah input memiliki nilai finite.
    for v in [v1, v2, v3] {
        if !v.iter().all(|x| x.is_finite()) {
            return None;
        }
    }

    // Basis pertama.
    let e1 = normalize(v1)?;

    // Basis kedua: kurangi proyeksi terhadap e1.
    let projection2 = scale(e1, dot(v2, e1));
    let u2 = subtract(v2, projection2);
    let e2 = normalize(u2)?;

    // Basis ketiga: kurangi proyeksi terhadap e1 dan e2.
    let projection31 = scale(e1, dot(v3, e1));
    let projection32 = scale(e2, dot(v3, e2));

    let u3 = subtract(
        subtract(v3, projection31),
        projection32,
    );

    let e3 = normalize(u3)?;

    Some([e1, e2, e3])
}

/// PROGRAM 11 (Minggu 13): Transformasi linear pada vektor, T(v) = A v.
///
/// `col0` dan `col1` adalah kolom pertama dan kedua dari A.
pub fn apply_linear_transform(col0: [f64; 2], col1: [f64; 2], v: [f64; 2]) -> [f64; 2] {
    //todo!("Hitung col0 * v[0] + col1 * v[1].")
     [
        col0[0] * v[0] + col1[0] * v[1],
        col0[1] * v[0] + col1[1] * v[1],
    ]
}

/// Transformasi linear pada ruang matriks 2 x 2, T(M) = A M B.
///
/// `a`, `m`, `b` disimpan baris per baris: `a[0]` adalah baris pertama A.
/// Perkalian dari kiri (A) dan dari kanan (B) keduanya diterapkan.
pub fn apply_matrix_operator(a: Mat2, m: Mat2, b: Mat2) -> Mat2 {
    //todo!("Hitung (A * M) * B.")
     let multiply = |x: Mat2, y: Mat2| -> Mat2 {
        [
            [
                x[0][0] * y[0][0] + x[0][1] * y[1][0],
                x[0][0] * y[0][1] + x[0][1] * y[1][1],
            ],
            [
                x[1][0] * y[0][0] + x[1][1] * y[1][0],
                x[1][0] * y[0][1] + x[1][1] * y[1][1],
            ],
        ]
    };

    let am = multiply(a, m);
    multiply(am, b)
}

/// MINGGU 14: Nilai eigen matriks 2 x 2 dari persamaan karakteristik.
///
/// `det(A - lambda I) = lambda^2 - tr(A) lambda + det(A) = 0`.
/// Kembalikan `Some((kecil, besar))` terurut menaik. Diskriminan dalam toleransi
/// EPS dianggap nol. Kembalikan `None` jika nilai eigen kompleks atau masukan tak hingga.
pub fn eigenvalues_2x2(a: Mat2) -> Option<(f64, f64)> {
    //todo!("Hitung trace dan determinan, lalu selesaikan persamaan kuadratnya.")
    if !a.iter().flatten().all(|x| x.is_finite()) {
        return None;
    }

    let trace = a[0][0] + a[1][1];
    let det = a[0][0] * a[1][1] - a[0][1] * a[1][0];

    let discriminant = trace * trace - 4.0 * det;

    if !trace.is_finite() || !det.is_finite() || !discriminant.is_finite() {
        return None;
    }

    if discriminant < -EPS {
        return None;
    }

    let sqrt_d = if discriminant.abs() <= EPS {
        0.0
    } else {
        discriminant.sqrt()
    };

    let lambda1 = (trace - sqrt_d) / 2.0;
    let lambda2 = (trace + sqrt_d) / 2.0;

    if !lambda1.is_finite() || !lambda2.is_finite() {
        return None;
    }

    Some((lambda1, lambda2))
}

/// MINGGU 14: Satu vektor basis ruang eigen untuk `lambda`, yaitu penyelesaian
/// tak nol dari `(A - lambda I) x = 0`.
///
/// Kembalikan `None` jika `lambda` bukan nilai eigen dari A.
/// Kelipatan skalar tak nol dari vektor eigen juga merupakan jawaban yang benar.
pub fn eigenspace_basis_2x2(a: Mat2, lambda: f64) -> Option<[f64; 2]> {
    //todo!("Bentuk A - lambda I, lalu cari satu penyelesaian tak nol.")
    if !a.iter().flatten().all(|x| x.is_finite()) || !lambda.is_finite() {
        return None;
    }

    let m = [
        [a[0][0] - lambda, a[0][1]],
        [a[1][0], a[1][1] - lambda],
    ];

    if m.iter().flatten().all(|x| x.abs() <= EPS) {
    return Some([1.0, 0.0]);
    }

    let v = if m[0][0].abs() + m[0][1].abs()
        >= m[1][0].abs() + m[1][1].abs()
    {
        [-m[0][1], m[0][0]]
    } else {
        [-m[1][1], m[1][0]]
    };

    let norm = v[0].hypot(v[1]);

    if !norm.is_finite() || norm <= EPS {
        return None;
    }

    let v = [v[0] / norm, v[1] / norm];

    let residual = [
        m[0][0] * v[0] + m[0][1] * v[1],
        m[1][0] * v[0] + m[1][1] * v[1],
    ];

    if residual[0].hypot(residual[1]) > EPS * 10.0 {
        return None;
    }

    Some(v)
}

/// MINGGU 14: Periksa apakah `v` bukan nol adalah vektor eigen untuk `lambda`.
///
/// Syaratnya `||v|| > EPS` dan `||A v - lambda v|| <= tol * ||v||`.
/// Di atas ambang norma tersebut, toleransi residu bersifat relatif terhadap
/// skala vektor. Kembalikan `false` jika ada masukan yang tidak berhingga
/// atau jika `tol < 0`.
pub fn verify_eigenvector(a: Mat2, lambda: f64, v: [f64; 2], tol: f64) -> bool {
    //todo!("Periksa ||A v - lambda v|| relatif terhadap ||v||.")
    if !a.iter().flatten().all(|x| x.is_finite())
        || !lambda.is_finite()
        || !v.iter().all(|x| x.is_finite())
        || !tol.is_finite()
        || tol < 0.0
    {
        return false;
    }

    let scale = v[0].abs().max(v[1].abs());

    if scale <= EPS {
        return false;
    }

    let normalized = [v[0] / scale, v[1] / scale];
    let norm_v = normalized[0].hypot(normalized[1]);

    let av = [
        a[0][0] * normalized[0] + a[0][1] * normalized[1],
        a[1][0] * normalized[0] + a[1][1] * normalized[1],
    ];

    let residual = [
        av[0] - lambda * normalized[0],
        av[1] - lambda * normalized[1],
    ];

    let norm_residual = residual[0].hypot(residual[1]);

    norm_residual <= tol * norm_v
}

#[cfg(test)]
mod tests;
