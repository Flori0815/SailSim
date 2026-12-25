//! Steuerung. In M1 nur der ideale Rudergänger, das Gieren ist gesperrt.

/// Der ideale Rudergänger hält den Kurs durchs Wasser: er dreht das Boot so, dass
/// Kielrichtung plus Abdrift dem Sollkurs entspricht. Die Referenz misst TWA
/// gegen die Bahn, deshalb muss die Bahn (nicht der Kiel) den Sollkurs halten.
/// Reglerzeitkonstante 5 s, frei gewählt; im Gleichgewicht ist die Gierrate null.
pub fn ideal_helm_yaw_rate(track: f64, course: f64) -> f64 {
    let tau = 2.0 * core::f64::consts::PI;
    let mut e = libm::fmod(course - track, tau);
    if e > 0.5 * tau {
        e -= tau;
    } else if e < -0.5 * tau {
        e += tau;
    }
    0.2 * e
}
