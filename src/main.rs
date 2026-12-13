use std::io::Write;
use std::net::{SocketAddr, TcpStream};
use std::sync::mpsc::{Sender, channel};
use std::{env, net::IpAddr, process, str::FromStr};
use std::{io, thread}; // -> pull args from command line

const MAX: u16 = 65535;

struct Arguments {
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

    let f = &argus[1];

    // case: only IP is passed (eg: [cargo run -- 192.168.1.1])
    if let Ok(ipaddr) = IpAddr::from_str(f) {
      if argus.len() != 2 {
        return Err("too many arguments");
      }
      Ok(Arguments {
        ipaddr,
        threads: 4, // taking default 4 threads
      })
    } else {
      // case: when help is asked
      let flag = f.as_str();
      let is_help = matches!(flag, "-h" | "-help" | "--help");
      if is_help && argus.len() == 2 {
        println!(
          "Usage: [OPTIONS] <IPADDR>
          \nOptions:
          \n  -j <THREADS>    Select how many threads you want
          \n  -h, --help      Show this message"
        );
        Err("help")
      } else if is_help {
        Err("too many arguments")
      } else if flag == "-j" {
        if argus.len() < 4 {
          return Err("not enough arguments");
        }
        let ipaddr = match IpAddr::from_str(&argus[3]) {
          Ok(s) => s,
          Err(_) => return Err("not a valid IPAddr; must contain a valid IPv4 or IPv6"),
        };
        let threads = match argus[2].parse::<u16>() {
          Ok(s) => s,
          Err(_) => return Err("failed to parse thread number"),
        };
        Ok(Arguments { ipaddr, threads })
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
    if TcpStream::connect(address).is_ok() {
      print!(".");
      io::stdout().flush().unwrap();
      tx.send(port).unwrap();
    }

    if (MAX - port) < num_threads {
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
      process::exit(1);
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
  println!();
  out.sort();

  for v in out {
    println!("{} is open", v);
  }
}
