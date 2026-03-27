use std::alloc::{GlobalAlloc, Layout, System};
use std::io::{self, Write, BufWriter};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

// --- MEMORY TRACKER START ---
struct TrackingAllocator;

static PEAK_ALLOCATED: AtomicUsize = AtomicUsize::new(0);
static CURRENT_ALLOCATED: AtomicUsize = AtomicUsize::new(0);

unsafe impl GlobalAlloc for TrackingAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let ptr = System.alloc(layout);
        if !ptr.is_null() {
            let size = layout.size();
            let current = CURRENT_ALLOCATED.fetch_add(size, Ordering::SeqCst) + size;
            // Update peak if current exceeds it
            let _ = PEAK_ALLOCATED.fetch_max(current, Ordering::SeqCst);
        }
        ptr
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        System.dealloc(ptr, layout);
        CURRENT_ALLOCATED.fetch_sub(layout.size(), Ordering::SeqCst);
    }
}

#[global_allocator]
static GLOBAL: TrackingAllocator = TrackingAllocator;
// --- MEMORY TRACKER END ---

fn main() -> io::Result<()> {
    let start = Instant::now();

    let stdout = io::stdout();
    let lock = stdout.lock();
    
    // BufWriter has a default capacity (usually 8 KB)
    let mut writer = BufWriter::new(lock);

    for i in 1..=2000000 {
        writeln!(writer, "{}", i)?;
    }

    writer.flush()?;

    let duration = start.elapsed();
    let peak_mem = PEAK_ALLOCATED.load(Ordering::SeqCst);

    println!("\n--- Execution Stats Rust ---");
    println!("Total time:   {:.4} ms", duration.as_secs_f64() * 1000.0);
    println!("Peak Memory:  {:.2} KB", peak_mem as f64 / 1024.0);

    Ok(())
}