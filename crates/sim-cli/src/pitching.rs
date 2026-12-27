//! Segel beim Stampfen: Was kostet es an Vortrieb, dämpft oder treibt es? Segelstreifen (feste Schot, träger
//! Auftrieb) gegen ORC-Beiwerte (zu jedem Windeinfall der beste Trimm).
use crate::m7::{yacht, TRIM_TIME};
use crate::*;
use sim_core::math::Quat;
use sim_core::trim::{apply, best_sail_trim, Steady};
use sim_core::waves::{Jonswap, Waves};
use std::f64::consts::PI;

pub fn report() -> Res<()> {
    forced()?;
    in_waves()
}

/// Erzwungenes Stampfen unter Segeln mit fester Schot: mittlerer Vortrieb und Dämpfung
fn forced() -> Res<()> {
    let b = Boat::from_toml(&read("boats/obrigado.toml")?)?;
    let y = strips(false, |x| *x = b.clone())?;
    let ys = y.clone().with_sails(&read("foils/sail.csv")?)?;
    let cases = [
        (10.0, 45.0, 6.0, 15.0, 1.0),
        (16.0, 45.0, 6.7, 24.0, 0.65),
        (16.0, 90.0, 7.1, 12.0, 0.75),
        (10.0, 90.0, 6.5, 8.0, 1.0),
    ];
    let out = parallel(&cases, |(tws, twa, v, h, flat)| {
        let mut t = String::new();
        let wind = LogWind::from_twa(tws * REF_KNOT, twa * DEG);
        let guess = Steady { speed: v * REF_KNOT, heel: h * DEG, leeway: 3.0 * DEG };
        let mut base = Sim::new(ys.clone(), SimState::at_rest(), 0.01);
        let (x, st) = best_sail_trim(&mut base, &wind, &guess)?;
        t += &format!(
            "{tws} kn {twa}°: Trimm {:.1}/{:.1}° v {:.2} heel {:.1}\n",
            x[0] / DEG,
            x[1] / DEG,
            st.speed / REF_KNOT,
            st.heel / DEG
        );
        for (name, strip, hold) in [
            ("Streifen, feste Schot", true, false),
            ("ORC, feste Schot", false, true),
            ("ORC, immer bester Trimm", false, false),
        ] {
            let mut rest = [0.0; 2];
            for (amp, w) in [(0.0, 2.5), (4.0, 1.5), (4.0, 2.5), (8.0, 2.5)] {
                let mut s = Sim::new(if strip { ys.clone() } else { y.clone() }, SimState::at_rest(), 0.01);
                if strip {
                    apply(&mut s, &x);
                } else {
                    s.controls.flat = *flat;
                    s.controls.red = 2.0;
                    s.state.q = Quat::from_euler(-st.heel, 0.0, 0.0);
                    s.state.nu[0] = st.speed;
                    s.trim_now(&wind);
                    s.controls.trim_time = if hold { TRIM_TIME } else { 0.0 };
                }
                let on = if strip { vec![Component::Main, Component::Jib] } else { vec![Component::Sails] };
                let (mut drive, mut heelm, mut damp, mut c) = (0.0, 0.0, 0.0, 0.0);
                let a = amp * DEG;
                let n = (2.0 * PI / w / 0.01).round() as usize;
                for i in 0..(16 * n) {
                    let ph = w * i as f64 * 0.01;
                    // Bahn waagerecht mit fester Fahrt, dazu Stampfen um O
                    let q = Quat::from_euler(-st.heel, a * ph.sin(), 0.0);
                    s.state.q = q;
                    s.state.pos.z = 0.0;
                    let vb = q.unrotate(Vec3::new(st.speed, 0.0, 0.0));
                    let wb = q.unrotate(Vec3::new(0.0, a * w * ph.cos(), 0.0));
                    s.state.nu = [vb.x, vb.y, vb.z, wb.x, wb.y, wb.z];
                    if i >= 8 * n {
                        let o = s.output(&FlatWater, &wind);
                        let f = |k: usize| on.iter().map(|c| o.track_loads[*c as usize][k]).sum::<f64>();
                        drive += f(0);
                        heelm += f(3);
                        damp -= f(4) * ph.cos();
                        c += ph.cos() * ph.cos();
                    }
                    s.step(&FlatWater, &wind);
                }
                let m = (8 * n) as f64;
                let (d, h) = (drive / m, heelm / m);
                if amp == 0.0 {
                    rest = [d, h];
                }
                t += &format!(
                    "  {name:24} ±{amp}° ω {w}: Vortrieb {d:.0} N ({:+.1} %), Krängungsmoment {:+.1} %, Dämpfung {:.0} Nms\n",
                    100.0 * (d / rest[0] - 1.0),
                    100.0 * (h / rest[1] - 1.0),
                    if amp > 0.0 { damp / c / (a * w) } else { 0.0 }
                );
            }
        }
        Some(t)
    });
    for o in out {
        println!("{}", o.unwrap_or("kein Trimm".into()));
    }
    Ok(())
}

/// Fahrt am Wind im Seegang mit Segelstreifen und fester Schot, dazu Stampfen und mittlerer Vortrieb
fn in_waves() -> Res<()> {
    let y = yacht("obrigado")?;
    let ys = y.clone().with_sails(&read("foils/sail.csv")?)?;
    let b = Boat::from_toml(&read("boats/obrigado.toml")?)?;
    let plain = strips(false, |x| *x = b.clone())?.with_sails(&read("foils/sail.csv")?)?;
    let set = [(10.0, 6.0, 15.0), (16.0, 6.7, 24.0)];
    let trims = parallel(&set, |(tws, v, h)| {
        let mut base = Sim::new(plain.clone(), SimState::at_rest(), 0.01);
        best_sail_trim(
            &mut base,
            &LogWind::from_twa(tws * REF_KNOT, 45.0 * DEG),
            &Steady { speed: v * REF_KNOT, heel: h * DEG, leeway: 3.0 * DEG },
        )
        .map(|x| x.0)
    });
    let jobs: Vec<_> = [0usize, 1]
        .into_iter()
        .flat_map(|k| {
            [(0.0, 3.0), (0.5, 3.0), (1.0, 4.0), (1.5, 5.0)]
                .into_iter()
                .flat_map(move |h| (1..=(if h.0 == 0.0 { 1u64 } else { 3 })).map(move |n| (k, h, n)))
        })
        .collect();
    let r = parallel(&jobs, |(k, (hs, tp), seed)| {
        let x = trims[*k]?;
        let (tws, _, _) = set[*k];
        let sea = Waves::sea(&Jonswap { hs: *hs, tp: *tp, gamma: 3.3 }, 45.0 * DEG + PI, 2.0, f64::INFINITY, 32, *seed);
        let wind = LogWind::from_twa(tws * REF_KNOT, 45.0 * DEG);
        let mut s = Sim::new(ys.clone(), SimState::at_rest(), 0.01);
        s.controls.course = 0.0;
        apply(&mut s, &x);
        (s.state.nu[0], s.state.slow[0]) = (2.5, 2.5);
        let (mut p0, mut pp, mut d) = ((0.0, 0.0), [0.0; 2], 0.0);
        for i in 0..18000 {
            s.step(&sea, &wind);
            if i == 6000 {
                p0 = (s.state.pos.x, s.state.pos.y);
            }
            if i >= 6000 {
                let e = s.state.q.to_euler().1;
                pp[0] += e / 12000.0;
                pp[1] += e * e / 12000.0;
                if i % 5 == 0 {
                    let o = s.output(&sea, &wind);
                    d += (o.track_loads[Component::Main as usize][0] + o.track_loads[Component::Jib as usize][0])
                        / 2400.0;
                }
            }
        }
        Some((
            ((s.state.pos.x - p0.0).hypot(s.state.pos.y - p0.1)) / 120.0 / REF_KNOT,
            (pp[1] - pp[0] * pp[0]).sqrt() / DEG,
            d,
        ))
    });
    for (j, r) in jobs.iter().zip(r) {
        println!("{} kn Hs {} seed {}: {:.2?}", set[j.0].0, j.1 .0, j.2, r);
    }
    Ok(())
}
