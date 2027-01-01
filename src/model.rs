use serde_json::{json, Value};
use std::{fs, path::Path};

pub type Project = Value;
pub fn new_project() -> Project {
    json!({"version":1,"name":"Proyecto sin guardar","duration":10,"format":"youtube",
    "width":1920,"height":1080,"tracks":["Pista 1","Pista 2","Pista 3","Pista 4"],
    "objects":[
    {"name":"Gráfica seno","kind":"graph","expression":"sin(x)","color":"#65d6ff","start":0,"duration":8,"visible":true,"track":"Pista 1","position":{"x":0.52,"y":0.54},"scale":1,"rotation":0,"opacity":1,"stroke_width":3},
    {"name":"Ejes","kind":"axes","expression":"","color":"#8290a5","start":0,"duration":10,"visible":true,"track":"Pista 2","position":{"x":0.52,"y":0.54},"scale":1,"rotation":0,"opacity":1,"stroke_width":3},
    {"name":"Título","kind":"text","expression":"f(x) = sin(x)","color":"#f1f4fa","start":0,"duration":10,"visible":true,"track":"Pista 3","position":{"x":0.035,"y":0.08},"scale":1,"rotation":0,"opacity":1,"stroke_width":3,"font_size":48,"font_family":"sans-serif","font_weight":400}
    ]})
}
pub fn num(v: &Value, key: &str, default: f64) -> f64 {
    v[key].as_f64().unwrap_or(default)
}
pub fn string<'a>(v: &'a Value, key: &str, default: &'a str) -> &'a str {
    v[key].as_str().unwrap_or(default)
}
pub fn normalize(mut p: Value) -> Result<Project, String> {
    if !p.is_object() || !p["objects"].is_array() {
        return Err("El archivo no contiene un proyecto válido.".into());
    }
    let defaults = new_project();
    for k in [
        "version", "name", "duration", "format", "width", "height", "tracks",
    ] {
        if p.get(k).is_none() {
            p[k] = defaults[k].clone();
        }
    }
    if !p["tracks"].is_array() {
        return Err("Las pistas deben ser una lista.".into());
    }
    let duration = p["duration"].clone();
    let mut tracks = p["tracks"].as_array().unwrap().clone();
    for o in p["objects"].as_array_mut().unwrap() {
        if !o.is_object() {
            return Err("Objeto de escena inválido.".into());
        }
        let font = if o["kind"] == "equation" {
            "Computer Modern"
        } else {
            "sans-serif"
        };
        let d = json!({"visible":true,"start":0,"duration":duration,"color":"#65d6ff","expression":"",
        "track":"Pista 1","position":{"x":0.52,"y":0.54},"scale":1,"rotation":0,"opacity":1,
        "stroke_width":3,"font_size":48,"font_family":font,"font_weight":400,
        "animation_in":"none","animation_out":"none","animation_in_duration":0.5,"animation_out_duration":0.5});
        for (k, v) in d.as_object().unwrap() {
            if o.get(k).is_none() {
                o[k] = v.clone();
            }
        }
        if !tracks.contains(&o["track"]) {
            tracks.push(o["track"].clone());
        }
    }
    p["tracks"] = Value::Array(tracks);
    Ok(p)
}
pub fn load(path: &Path) -> Result<Project, String> {
    let data = fs::read_to_string(path).map_err(|e| e.to_string())?;
    normalize(serde_json::from_str(&data).map_err(|e| e.to_string())?)
}
pub fn save(path: &Path, p: &Project) -> Result<(), String> {
    fs::write(
        path,
        serde_json::to_string_pretty(p).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())
}
pub fn add(p: &mut Project, kind: &str, name: &str, expr: &str, time: f64) -> usize {
    let tracks = p["tracks"].as_array().unwrap();
    let track = tracks
        .iter()
        .rev()
        .find(|t| {
            !p["objects"]
                .as_array()
                .unwrap()
                .iter()
                .any(|o| o["track"] == **t)
        })
        .and_then(Value::as_str)
        .map(str::to_owned);
    let track = track.unwrap_or_else(|| {
        let mut n = 1;
        while p["tracks"]
            .as_array()
            .unwrap()
            .contains(&json!(format!("Pista {n}")))
        {
            n += 1;
        }
        let t = format!("Pista {n}");
        p["tracks"].as_array_mut().unwrap().push(json!(t));
        t
    });
    let duration = (num(p, "duration", 10.) - time).max(0.1);
    let objects = p["objects"].as_array_mut().unwrap();
    objects.push(json!({"name":name,"kind":kind,"expression":expr,"color":if kind=="text" {"#f1f4fa"} else {"#65d6ff"},
    "start":time,"duration":duration,"visible":true,"track":track,"position":{"x":0.5,"y":0.5},
    "scale":1,"rotation":0,"opacity":1,"stroke_width":3,"font_size":48,"font_family":"sans-serif"}));
    objects.len() - 1
}
pub fn split(p: &mut Project, i: usize, t: f64) -> Option<usize> {
    let objects = p["objects"].as_array_mut()?;
    let mut copy = objects.get(i)?.clone();
    let start = num(&copy, "start", 0.);
    let end = start + num(&copy, "duration", 0.);
    if t <= start || t >= end {
        return None;
    }
    objects[i]["duration"] = json!(t - start);
    copy["start"] = json!(t);
    copy["duration"] = json!(end - t);
    copy["name"] = json!(format!("{} (corte)", string(&copy, "name", "Objeto")));
    objects.insert(i + 1, copy);
    Some(i + 1)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn roundtrip_defaults() {
        let p = new_project();
        assert_eq!(
            normalize(p.clone()).unwrap()["objects"]
                .as_array()
                .unwrap()
                .len(),
            3
        );
        assert!(normalize(json!({})).is_err());
    }
    #[test]
    fn splitting() {
        let mut p = new_project();
        assert_eq!(split(&mut p, 0, 3.), Some(1));
        assert_eq!(num(&p["objects"][1], "duration", 0.), 5.);
        assert!(split(&mut p, 0, 3.).is_none());
    }
    #[test]
    fn tracks() {
        let mut p = new_project();
        let i = add(&mut p, "circle", "Círculo", "", 0.);
        assert_eq!(p["objects"][i]["track"], "Pista 4");
    }
}
