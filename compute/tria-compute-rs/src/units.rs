// Dimensional analysis with SI 7 base dimensions: [m, kg, s, A, K, mol, cd]

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct UnitDef {
    pub symbol: &'static str,
    pub scale_to_si: f64,
    pub dim: [i8; 7],
}

fn lookup_linear_unit(u: &str) -> Option<UnitDef> {
    // [m, kg, s, A, K, mol, cd]
    let d_len = [1, 0, 0, 0, 0, 0, 0];
    let d_mass = [0, 1, 0, 0, 0, 0, 0];
    let d_time = [0, 0, 1, 0, 0, 0, 0];
    let d_freq = [0, 0, -1, 0, 0, 0, 0];
    let d_vel = [1, 0, -1, 0, 0, 0, 0];
    let d_area = [2, 0, 0, 0, 0, 0, 0];
    let d_vol = [3, 0, 0, 0, 0, 0, 0];
    let d_force = [1, 1, -2, 0, 0, 0, 0];
    let d_press = [-1, 1, -2, 0, 0, 0, 0];
    let d_energy = [2, 1, -2, 0, 0, 0, 0];
    let d_power = [2, 1, -3, 0, 0, 0, 0];
    let d_curr = [0, 0, 0, 1, 0, 0, 0];
    let d_volt = [2, 1, -3, -1, 0, 0, 0];
    let d_ohm = [2, 1, -3, -2, 0, 0, 0];
    let d_cap = [-2, -1, 4, 2, 0, 0, 0];
    let d_ind = [2, 1, -2, -2, 0, 0, 0];
    let d_angle = [0, 0, 0, 0, 0, 0, 0];

    let table: &[UnitDef] = &[
        // Length
        UnitDef { symbol: "m", scale_to_si: 1.0, dim: d_len },
        UnitDef { symbol: "km", scale_to_si: 1000.0, dim: d_len },
        UnitDef { symbol: "cm", scale_to_si: 0.01, dim: d_len },
        UnitDef { symbol: "mm", scale_to_si: 0.001, dim: d_len },
        UnitDef { symbol: "um", scale_to_si: 1e-6, dim: d_len },
        UnitDef { symbol: "nm", scale_to_si: 1e-9, dim: d_len },
        UnitDef { symbol: "in", scale_to_si: 0.0254, dim: d_len },
        UnitDef { symbol: "ft", scale_to_si: 0.3048, dim: d_len },
        UnitDef { symbol: "yd", scale_to_si: 0.9144, dim: d_len },
        UnitDef { symbol: "mi", scale_to_si: 1609.344, dim: d_len },
        // Mass
        UnitDef { symbol: "kg", scale_to_si: 1.0, dim: d_mass },
        UnitDef { symbol: "g", scale_to_si: 0.001, dim: d_mass },
        UnitDef { symbol: "mg", scale_to_si: 1e-6, dim: d_mass },
        UnitDef { symbol: "t", scale_to_si: 1000.0, dim: d_mass },
        UnitDef { symbol: "lb", scale_to_si: 0.45359237, dim: d_mass },
        UnitDef { symbol: "oz", scale_to_si: 0.028349523125, dim: d_mass },
        // Time
        UnitDef { symbol: "s", scale_to_si: 1.0, dim: d_time },
        UnitDef { symbol: "ms", scale_to_si: 1e-3, dim: d_time },
        UnitDef { symbol: "us", scale_to_si: 1e-6, dim: d_time },
        UnitDef { symbol: "ns", scale_to_si: 1e-9, dim: d_time },
        UnitDef { symbol: "min", scale_to_si: 60.0, dim: d_time },
        UnitDef { symbol: "h", scale_to_si: 3600.0, dim: d_time },
        UnitDef { symbol: "day", scale_to_si: 86400.0, dim: d_time },
        // Frequency
        UnitDef { symbol: "Hz", scale_to_si: 1.0, dim: d_freq },
        UnitDef { symbol: "kHz", scale_to_si: 1e3, dim: d_freq },
        UnitDef { symbol: "MHz", scale_to_si: 1e6, dim: d_freq },
        UnitDef { symbol: "GHz", scale_to_si: 1e9, dim: d_freq },
        // Velocity
        UnitDef { symbol: "m/s", scale_to_si: 1.0, dim: d_vel },
        UnitDef { symbol: "km/h", scale_to_si: 1.0 / 3.6, dim: d_vel },
        UnitDef { symbol: "mph", scale_to_si: 0.44704, dim: d_vel },
        UnitDef { symbol: "kn", scale_to_si: 1852.0 / 3600.0, dim: d_vel },
        // Area & Volume
        UnitDef { symbol: "m2", scale_to_si: 1.0, dim: d_area },
        UnitDef { symbol: "cm2", scale_to_si: 1e-4, dim: d_area },
        UnitDef { symbol: "mm2", scale_to_si: 1e-6, dim: d_area },
        UnitDef { symbol: "km2", scale_to_si: 1e6, dim: d_area },
        UnitDef { symbol: "m3", scale_to_si: 1.0, dim: d_vol },
        UnitDef { symbol: "L", scale_to_si: 1e-3, dim: d_vol },
        UnitDef { symbol: "mL", scale_to_si: 1e-6, dim: d_vol },
        // Force & Pressure
        UnitDef { symbol: "N", scale_to_si: 1.0, dim: d_force },
        UnitDef { symbol: "kN", scale_to_si: 1e3, dim: d_force },
        UnitDef { symbol: "kgf", scale_to_si: 9.80665, dim: d_force },
        UnitDef { symbol: "Pa", scale_to_si: 1.0, dim: d_press },
        UnitDef { symbol: "kPa", scale_to_si: 1e3, dim: d_press },
        UnitDef { symbol: "MPa", scale_to_si: 1e6, dim: d_press },
        UnitDef { symbol: "bar", scale_to_si: 1e5, dim: d_press },
        UnitDef { symbol: "atm", scale_to_si: 101325.0, dim: d_press },
        UnitDef { symbol: "psi", scale_to_si: 6894.757293168361, dim: d_press },
        // Energy & Power
        UnitDef { symbol: "J", scale_to_si: 1.0, dim: d_energy },
        UnitDef { symbol: "kJ", scale_to_si: 1e3, dim: d_energy },
        UnitDef { symbol: "MJ", scale_to_si: 1e6, dim: d_energy },
        UnitDef { symbol: "Wh", scale_to_si: 3600.0, dim: d_energy },
        UnitDef { symbol: "kWh", scale_to_si: 3.6e6, dim: d_energy },
        UnitDef { symbol: "cal", scale_to_si: 4.184, dim: d_energy },
        UnitDef { symbol: "kcal", scale_to_si: 4184.0, dim: d_energy },
        UnitDef { symbol: "eV", scale_to_si: 1.602176634e-19, dim: d_energy },
        UnitDef { symbol: "W", scale_to_si: 1.0, dim: d_power },
        UnitDef { symbol: "mW", scale_to_si: 1e-3, dim: d_power },
        UnitDef { symbol: "kW", scale_to_si: 1e3, dim: d_power },
        UnitDef { symbol: "MW", scale_to_si: 1e6, dim: d_power },
        // Electricity
        UnitDef { symbol: "A", scale_to_si: 1.0, dim: d_curr },
        UnitDef { symbol: "mA", scale_to_si: 1e-3, dim: d_curr },
        UnitDef { symbol: "uA", scale_to_si: 1e-6, dim: d_curr },
        UnitDef { symbol: "V", scale_to_si: 1.0, dim: d_volt },
        UnitDef { symbol: "mV", scale_to_si: 1e-3, dim: d_volt },
        UnitDef { symbol: "kV", scale_to_si: 1e3, dim: d_volt },
        UnitDef { symbol: "ohm", scale_to_si: 1.0, dim: d_ohm },
        UnitDef { symbol: "kohm", scale_to_si: 1e3, dim: d_ohm },
        UnitDef { symbol: "Mohm", scale_to_si: 1e6, dim: d_ohm },
        UnitDef { symbol: "F", scale_to_si: 1.0, dim: d_cap },
        UnitDef { symbol: "mF", scale_to_si: 1e-3, dim: d_cap },
        UnitDef { symbol: "uF", scale_to_si: 1e-6, dim: d_cap },
        UnitDef { symbol: "nF", scale_to_si: 1e-9, dim: d_cap },
        UnitDef { symbol: "pF", scale_to_si: 1e-12, dim: d_cap },
        UnitDef { symbol: "H", scale_to_si: 1.0, dim: d_ind },
        UnitDef { symbol: "mH", scale_to_si: 1e-3, dim: d_ind },
        UnitDef { symbol: "uH", scale_to_si: 1e-6, dim: d_ind },
        // Angle (dimensionless)
        UnitDef { symbol: "rad", scale_to_si: 1.0, dim: d_angle },
        UnitDef { symbol: "deg", scale_to_si: std::f64::consts::PI / 180.0, dim: d_angle },
    ];
    for item in table {
        if item.symbol == u {
            return Some(*item);
        }
    }
    None
}

fn is_temp_unit(u: &str) -> bool {
    matches!(u, "K" | "C" | "degC" | "F" | "degF")
}

fn is_info_unit(u: &str) -> Option<f64> {
    match u {
        "b" | "bit" => Some(1.0),
        "B" | "byte" => Some(8.0),
        "KB" => Some(8.0 * 1e3),
        "MB" => Some(8.0 * 1e6),
        "GB" => Some(8.0 * 1e9),
        "TB" => Some(8.0 * 1e12),
        "KiB" => Some(8.0 * 1024.0),
        "MiB" => Some(8.0 * 1024.0 * 1024.0),
        "GiB" => Some(8.0 * 1024.0 * 1024.0 * 1024.0),
        "TiB" => Some(8.0 * 1024.0 * 1024.0 * 1024.0 * 1024.0),
        _ => None,
    }
}

pub fn convert_unit(value: f64, from: &str, to: &str) -> Result<(f64, String), String> {
    if !value.is_finite() {
        return Err("value must be finite".to_string());
    }
    let f = from.trim();
    let t = to.trim();

    if is_temp_unit(f) || is_temp_unit(t) {
        if !is_temp_unit(f) || !is_temp_unit(t) {
            return Err(format!("DIM_MISMATCH: cannot convert '{}' to '{}'", f, t));
        }
        let kelvin = match f {
            "K" => value,
            "C" | "degC" => value + 273.15,
            "F" | "degF" => (value - 32.0) * (5.0 / 9.0) + 273.15,
            _ => unreachable!(),
        };
        if kelvin < 0.0 {
            return Err("DOMAIN_ERROR: temperature below absolute zero (0 K)".to_string());
        }
        let out = match t {
            "K" => kelvin,
            "C" | "degC" => kelvin - 273.15,
            "F" | "degF" => (kelvin - 273.15) * (9.0 / 5.0) + 32.0,
            _ => unreachable!(),
        };
        return Ok((out, "temperature".to_string()));
    }

    if let (Some(sf), Some(st)) = (is_info_unit(f), is_info_unit(t)) {
        return Ok((value * sf / st, "information".to_string()));
    }
    if is_info_unit(f).is_some() || is_info_unit(t).is_some() {
        return Err(format!("DIM_MISMATCH: cannot convert '{}' to '{}'", f, t));
    }

    let uf = lookup_linear_unit(f).ok_or_else(|| format!("UNKNOWN_UNIT: '{}'", f))?;
    let ut = lookup_linear_unit(t).ok_or_else(|| format!("UNKNOWN_UNIT: '{}'", t))?;
    if uf.dim != ut.dim {
        return Err(format!(
            "DIM_MISMATCH: '{}' {:?} != '{}' {:?}",
            f, uf.dim, t, ut.dim
        ));
    }
    let si = value * uf.scale_to_si;
    let out = si / ut.scale_to_si;
    let dim_str = format!(
        "m^{} kg^{} s^{} A^{} K^{} mol^{} cd^{}",
        uf.dim[0], uf.dim[1], uf.dim[2], uf.dim[3], uf.dim[4], uf.dim[5], uf.dim[6]
    );
    Ok((out, dim_str))
}
