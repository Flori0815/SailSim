//! Interpolation wie in der Referenz: stückweise linear mit linearer
//! Extrapolation (scipy `make_interp_spline(k=1)`, `interp1d(extrapolate)`)
//! und kubischer Spline mit "not-a-knot"-Rand (`make_interp_spline(k=3)`).

fn check(x: &[f64], y: &[f64], min: usize) -> Result<(), String> {
    if x.len() != y.len() || x.len() < min {
        return Err(format!("Stützstellen passen nicht: {} x, {} y, mindestens {min}", x.len(), y.len()));
    }
    if x.windows(2).any(|w| w[1] <= w[0]) {
        return Err("Stützstellen nicht streng steigend".into());
    }
    Ok(())
}

/// Index i des Intervalls [x_i, x_{i+1}], außerhalb das Randintervall.
pub fn interval(x: &[f64], t: f64) -> usize {
    x[1..x.len() - 1].partition_point(|&k| k <= t)
}

#[derive(Clone, Debug)]
pub struct Linear {
    x: Vec<f64>,
    y: Vec<f64>,
}

impl Linear {
    pub fn new(x: &[f64], y: &[f64]) -> Result<Self, String> {
        check(x, y, 2)?;
        Ok(Self { x: x.to_vec(), y: y.to_vec() })
    }
    pub fn eval(&self, t: f64) -> f64 {
        let i = interval(&self.x, t);
        let f = (t - self.x[i]) / (self.x[i + 1] - self.x[i]);
        self.y[i] + f * (self.y[i + 1] - self.y[i])
    }
}

#[derive(Clone, Debug)]
pub struct Cubic {
    x: Vec<f64>,
    y: Vec<f64>,
    /// zweite Ableitungen an den Stützstellen
    m: Vec<f64>,
}

impl Cubic {
    pub fn new(x: &[f64], y: &[f64]) -> Result<Self, String> {
        check(x, y, 4)?;
        let n = x.len();
        let h: Vec<f64> = x.windows(2).map(|w| w[1] - w[0]).collect();
        let mut a = vec![vec![0.0; n]; n];
        let mut b = vec![0.0; n];
        for i in 1..n - 1 {
            a[i][i - 1] = h[i - 1];
            a[i][i] = 2.0 * (h[i - 1] + h[i]);
            a[i][i + 1] = h[i];
            b[i] = 6.0 * ((y[i + 1] - y[i]) / h[i] - (y[i] - y[i - 1]) / h[i - 1]);
        }
        // not-a-knot: dritte Ableitung stetig an der zweiten und vorletzten Stelle
        a[0][0] = h[1];
        a[0][1] = -(h[0] + h[1]);
        a[0][2] = h[0];
        a[n - 1][n - 3] = h[n - 2];
        a[n - 1][n - 2] = -(h[n - 3] + h[n - 2]);
        a[n - 1][n - 1] = h[n - 3];
        Ok(Self { x: x.to_vec(), y: y.to_vec(), m: solve_dense(a, b) })
    }
    pub fn eval(&self, t: f64) -> f64 {
        let i = interval(&self.x, t);
        let h = self.x[i + 1] - self.x[i];
        let (a, b) = ((self.x[i + 1] - t) / h, (t - self.x[i]) / h);
        a * self.y[i]
            + b * self.y[i + 1]
            + ((a * a * a - a) * self.m[i] + (b * b * b - b) * self.m[i + 1]) * h * h / 6.0
    }
}

fn solve_dense(mut a: Vec<Vec<f64>>, mut b: Vec<f64>) -> Vec<f64> {
    let n = b.len();
    for c in 0..n {
        let p = (c..n).max_by(|&i, &j| a[i][c].abs().total_cmp(&a[j][c].abs())).unwrap();
        a.swap(c, p);
        b.swap(c, p);
        for r in c + 1..n {
            let f = a[r][c] / a[c][c];
            for k in c..n {
                a[r][k] -= f * a[c][k];
            }
            b[r] -= f * b[c];
        }
    }
    for r in (0..n).rev() {
        let s: f64 = (r + 1..n).map(|k| a[r][k] * b[k]).sum();
        b[r] = (b[r] - s) / a[r][r];
    }
    b
}
