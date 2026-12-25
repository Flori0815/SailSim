# Physik, Stand M2

## Koordinaten

Welt NED, Körper x vorn, y Steuerbord, z unten, Ursprung O in Mitte LWL auf der
Ruhewasserlinie. Intern SI und Radiant. TWA positiv = Wind von Steuerbord.
Krängung und Abdrift werden positiv nach Lee ausgegeben.

## Bewegungsgleichung

    (M + A) ν̇ + C(ν) ν = Σ τ_i + Gᵀλ      G ν̇ = Vorgabe

C(ν)ν folgt für M und A gemeinsam aus Kirchhoffs Gleichungen (`body::kirchhoff`).
Mit GZ-Kurve (M1) sind Tauchen, Stampfen und Gieren über G gesperrt, mit
Rumpfnetz (M2) nur das Gieren. Die Sperren beziehen
sich auf den **Horizont**, nicht auf den gekrängten Körper. λ sind die
Reaktionen, also das, was Auftrieb und Ruder ab M2/M3 leisten müssen.

Gieren ist vorgegeben: ein idealer Rudergänger hält die *Bahn* (Kiel + Abdrift)
auf Sollkurs, weil die Referenz TWA gegen die Bahn misst.

## Kräfte (Stufe A)

Alle Formeln wie Python-VPP; Funktionsnamen stehen im Quelltext.

| Komponente | Modell |
|---|---|
| Segel | ORC-Beiwerte mit `flat`, `RED`; scheinbarer Wind in Höhe des Flächenschwerpunkts |
| Windwiderstand | Rumpffläche, Wind in halber Freibordhöhe |
| Reibung Rumpf | Hughes-Linie, Formfaktor 1,05 |
| Reibung Anhänge | fünf Streifen, ORC-Reibungslinie |
| Restwiderstand | ORC-Tabelle über Fn, LVR, BTR; Kiel getrennt |
| Induziert | je Träger aus Seitenkraft und effektiver Spannweite |
| Seitenkraft | linear in der Abdrift: Rumpf, Kiel, Ruder |
| Momente | GZ-Kurve, Fahrtanteil, Crew, Hebel der Seitenkraft |

## Rumpfnetz (M2)

`hull/form.rs` erzeugt den Rumpf aus Hauptmaßen, `hull/mesh.rs` schneidet das Netz
an `WaterSurface::elevation` und integriert hydrostatischen plus dynamischen Druck.
Froude-Krylov-Kräfte kommen damit in M7 ohne Änderung am Rumpf dazu. Kiel und
Ruder sind als Volumenkörper im selben Netz.

Der Schwerpunkt folgt aus GM und trimmfreier Schwimmlage. Tauchen und Stampfen
sind konstant linear gedämpft. Die Segelkräfte erzeugen nun ein Stampfmoment, die
Widerstände greifen vereinfacht in O an. Die Stabilität in Fahrt und die Crew
bleiben wie in Stufe A.

## Was die Referenz nicht hat (nur transient wirksam)

- **Trägheit und Zusatzmassen** (`sim::added_mass`): Potentialtheorie ohne freie
  Oberfläche, Trägheitsradien nach Faustwerten.
- **Rolldämpfung**: Rollgeschwindigkeit verändert die Anströmung von Segel und Kiel.
  Kein eigener Beiwert.
- **Abreißen jenseits 15° Abdrift**: Seitenkraft wird bis 30° aus- und ein
  Querwiderstand eingeblendet. Ohne das trieb das Boot beim Anfahren rückwärts.
- **Bahn oder Kiel als Bezug**: unter 1 m/s zählt zunehmend der Kiel.
- **Munk-Moment**: wird berechnet und geloggt, ist aber abgeschaltet.
