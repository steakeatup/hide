use super::*;

/// How much later a line reaches hided through a room than through the pipe
/// it came on before, and what a round trip takes, printed for the pull
/// request; not a check, since a busy machine decides both.
#[test]
fn measure_a_line_through_a_room_beside_a_plain_pipe() {
    const LINES: usize = 2000;
    const EVERY_US: u64 = 2000;
    let asks = format!("stamp {LINES} {EVERY_US}");
    let now = || {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos() as u64
    };
    let late = |text: &str| -> Option<u64> {
        let at = text.strip_prefix("{\"at\":")?.split(',').next()?;
        Some(now().saturating_sub(at.parse().ok()?))
    };
    let say = |what: &str, mut late: Vec<u64>| {
        late.sort_unstable();
        let at = |part: f64| late[((late.len() - 1) as f64 * part) as usize] as f64 / 1000.0;
        println!(
            "{what}: {} lines, p50 {:.0} us, p95 {:.0} us, p99 {:.0} us, max {:.0} us",
            late.len(),
            at(0.5),
            at(0.95),
            at(0.99),
            at(1.0)
        );
    };
    let house = house();
    for round in 1..=3 {
        let request = house.request(&[]);
        let mut command = std::process::Command::new(&request.program[0]);
        command
            .args(&request.program[1..])
            .envs(request.env)
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped());
        let mut child = OwnedChild::spawn_tied(&mut command).unwrap();
        let mut stdin = child.take_stdin().unwrap();
        stdin.write_all(format!("{asks}\n").as_bytes()).unwrap();
        let stdout = std::io::BufReader::new(child.take_stdout().unwrap());
        let direct: Vec<u64> = std::io::BufRead::lines(stdout)
            .filter_map(|line| late(&line.unwrap()))
            .take(LINES)
            .collect();
        drop(child);
        say(&format!("round {round}, pipe"), direct);

        let record = house.start(&[]);
        let mut client = house.connect(&record.room, None);
        client.say(&asks);
        let mut through = Vec::new();
        while through.len() < LINES {
            let line = client.line();
            through.extend(late(&String::from_utf8_lossy(&line.bytes)));
        }
        say(&format!("round {round}, room"), through);
        let mut trips = Vec::new();
        for _ in 0..500 {
            let begun = Instant::now();
            client.say("ping");
            client.until(&heard(4));
            trips.push(begun.elapsed().as_nanos() as u64);
        }
        say(&format!("round {round}, room round trip"), trips);
        house.rooms.end(&record.room).unwrap();
    }
    panic!("measured");
}
