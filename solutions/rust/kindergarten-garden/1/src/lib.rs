
fn match_plant(plant: char) -> &'static str {
    match plant {
        'G' => "grass",
        'C' => "clover",
        'R' => "radishes",
        _ => "violets"
        
    }
}

pub fn plants(diagram: &str, student: &str) -> Vec<&'static str> {
    let index = student.as_bytes().first().expect("Shouldn't be empty") - b'A';
    let lignes = diagram.lines();
    let mut res = Vec::new();
    lignes.into_iter().for_each(|lign| {
        res.push(match_plant(lign.as_bytes()[index as usize * 2] as char));
        res.push(match_plant(lign.as_bytes()[index as usize * 2 + 1] as char));
    });
    res
}
