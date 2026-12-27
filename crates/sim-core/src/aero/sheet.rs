//! Segel bei fester Schot: Wie ändern sich Auftrieb und Widerstand, wenn der scheinbare Wind von dem Winkel
//! abweicht, für den getrimmt ist?
//!
//! ORC-Beiwerte gelten für den besten Trimm bei jedem Windwinkel. In Wellen und Böen trimmt niemand so schnell
//! nach; Persson (Chalmers 2025, Abschnitt 2.4, https://research.chalmers.se/publication/546243) nennt das als
//! Schwäche solcher Rechnungen. Die Kennlinie kommt deshalb aus den eigenen Segelstreifen (Traglinie mit
//! Profilpolaren samt Abriss): je Windwinkel der Trimm mit der höchsten Fahrt, dann den Wind gedreht, ohne die
//! Schot anzufassen. Erzeugt mit `sailsim sheet`.
use crate::interp::interval;

const TABLE: &str = include_str!("sheet.csv");

struct Grid {
    trim: Vec<f64>,
    off: Vec<f64>,
    /// [Segel][Trimm][Abweichung]: Auftrieb und Widerstand gegen die im Trimm
    ratio: Vec<[f64; 2]>,
}

fn grid() -> &'static Grid {
    static GRID: std::sync::OnceLock<Grid> = std::sync::OnceLock::new();
    GRID.get_or_init(|| {
        let rows: Vec<Vec<f64>> = TABLE
            .lines()
            .filter(|l| l.starts_with(|c: char| c.is_ascii_digit()))
            .map(|l| l.split(',').map(|x| x.parse().expect("sheet.csv")).collect())
            .collect();
        let list = |k: usize| {
            let mut v: Vec<f64> = rows.iter().map(|r| r[k]).collect();
            v.sort_by(f64::total_cmp);
            v.dedup();
            v
        };
        let g = Grid { trim: list(1), off: list(2), ratio: rows.iter().map(|r| [r[3], r[4]]).collect() };
        assert_eq!(g.ratio.len(), 2 * g.trim.len() * g.off.len(), "sheet.csv");
        g
    })
}

/// Auftrieb und Widerstand gegen die im Trimm. `trimmed`: Windwinkel des Trimms, `off`: Abweichung davon
/// (positiv = Wind raumer), Grad. Außerhalb der Tabelle gilt ihr Rand
pub fn ratio(code0: bool, trimmed: f64, off: f64) -> [f64; 2] {
    let g = grid();
    let cell = |x: &[f64], t: f64| {
        let i = interval(x, t);
        (i, ((t - x[i]) / (x[i + 1] - x[i])).clamp(0.0, 1.0))
    };
    let ((i, a), (j, b)) = (cell(&g.trim, trimmed), cell(&g.off, off));
    let at = |i: usize, j: usize| g.ratio[(usize::from(code0) * g.trim.len() + i) * g.off.len() + j];
    core::array::from_fn(|k| {
        (1.0 - a) * ((1.0 - b) * at(i, j)[k] + b * at(i, j + 1)[k])
            + a * ((1.0 - b) * at(i + 1, j)[k] + b * at(i + 1, j + 1)[k])
    })
}
