const LONG:u32=3000;
struct Waits {
    takes: u32,
    ready: bool,
}

/// Which of the jobs that wait (the oldest first) one of `threads` threads is to record now: the oldest, unless there is one that can begin and takes at
/// least [`LONG`], and at least half as long as the rest would keep the others busy. (How long a job takes has in it what its thread stood, so the rest
/// looks longer than it is, and what begins just in time ends the frame.) The longest of those, if there are several.
fn choice(waits: &[Waits], threads: u32) -> usize {
    let all: u64 = waits.iter().map(|w| u64::from(w.takes)).sum();
    let others = 2 * u64::from(threads.max(2) - 1);
    let mut chosen = (0, LONG - 1);
    for (k, w) in waits.iter().enumerate() {
        if w.ready && w.takes > chosen.1 && u64::from(w.takes) * others >= all - u64::from(w.takes) {
            chosen = (k, w.takes);
        }
    }
    chosen.0
}

#[test]
fn queue_sweep(){
 for threads in 2..=16 {
  for n in 1..=128 {
   for idx in 0..n {
    for ready in [false,true] {
     let waits:Vec<_>=(0..n).map(|i|Waits{takes:if i==idx{100}else{7000},ready:i!=idx||ready}).collect();
     let lighting=Some(idx);
     let got=lighting.filter(|&i| waits[i].ready).unwrap_or_else(|| choice(&waits[..n], threads));
     assert_eq!(got,if ready {idx} else {choice(&waits,threads)});
    }
   }
  }
 }
}
