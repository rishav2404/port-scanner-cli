use core::str;
use std::io::Write;
use std::net::{SocketAddr, TcpStream};
use std::sync::mpsc::{Sender, channel};
use std::{env, net::IpAddr, process, str::FromStr};
use std::{io, thread}; // -> pull args from command line

const MAX: u16 = 65535;

struct Arguments {
  flag: String,
  ipaddr: IpAddr,
  threads: u16,
}

impl Arguments {
  fn new(argus: &[String]) -> Result<Arguments, &'static str> {
    if argus.len() < 2 {
      return Err("not enough arguments");
    } else if argus.len() > 4 {
      return Err("too many arguments");
    }

    let f = argus[1].clone();

    if let Ok(ipaddr) = IpAddr::from_str(&f) {
      Ok(Arguments {
        flag: String::from(""),
        ipaddr,
        threads: 4,
      })
    } else {
      let flag = argus[1].clone();
      if flag.contains("-h") || flag.contains("-help") && argus.len() == 2 {
        println!(
          "Usage: -j to select how many threads you want
              \r\n      -h or --help to show this message"
        );
        Err("help")
      } else if flag.contains("-h") || flag.contains("-help") {
        Err("too many arguments")
      } else if flag.contains("-j") {
        let ipaddr = match IpAddr::from_str(&argus[3]) {
          Ok(s) => s,
          Err(_) => return Err("not a valid IPAddr; must be IPv4 or IPv6"),
        };
        let threads = match argus[2].parse::<u16>() {
          Ok(s) => s,
          Err(_) => return Err("failed to parse thread number"),
        };
        Ok(Arguments {
          flag,
          ipaddr,
          threads,
        })
      } else {
        Err("Invalid syntax")
      }
    }
  }
}

fn scan(tx: Sender<u16>, start_port: u16, addr: IpAddr, num_threads: u16) {
  let mut port = start_port + 1;
  loop {
    let address = SocketAddr::from((addr, port));
    match TcpStream::connect(address) {
      Ok(_) => {
        println!(".");
        io::stdout().flush().unwrap();
        tx.send(port).unwrap();
      }
      Err(_) => {}
    }

    if (MAX - port) <= num_threads {
      break;
    }
    port += num_threads;
  }
}

fn main() {
  let argms: Vec<String> = env::args().collect();
  let program = argms[0].clone();
  let arguments = Arguments::new(&argms).unwrap_or_else(|err| {
    if err.contains("help") {
      process::exit(0);
    } else {
      eprintln!("{} program parsing arguments: {}", program, err);
      process::exit(0);
    }
  });

  let num_threads = arguments.threads;
  let addr = arguments.ipaddr;
  let (tx, rx) = channel();
  for i in 0..num_threads {
    let tx = tx.clone();

    thread::spawn(move || {
      scan(tx, i, addr, num_threads);
    });
  }

  let mut out = vec![];
  drop(tx);
  for p in rx {
    out.push(p);
  }
  println!("");
  out.sort();

  for v in out {
    println!("{} is open", v);
  }
}
