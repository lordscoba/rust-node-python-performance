import time
import sys
import os

try:
    import resource
except ImportError:
    resource = None

def get_peak_rss_mb():
    if not resource:
        return None

    usage = resource.getrusage(resource.RUSAGE_SELF).ru_maxrss

    # Linux = KB, macOS = bytes
    if sys.platform == "darwin":
        return usage / (1024 * 1024)  # bytes → MB
    else:
        return usage / 1024  # KB → MB

start_time = time.perf_counter()

# --- FIX: range(1, 2_000_001) to include the 2,000,000th number ---
# This creates a list of strings in memory
lines = [f"{i}\n" for i in range(1, 2_000_001)]

# Join is O(n) and much more memory-efficient than +=
output = "".join(lines)

# Write to stdout bypasses the slower print() overhead
sys.stdout.write(output)

end_time = time.perf_counter()

print("\n--- Python Execution Stats ---")
print(f"Total time:   {(end_time - start_time) * 1000:.4f} ms")

# sys.getsizeof only measures the string, not the 'lines' list used to build it
print(f"Final String Size: {sys.getsizeof(output) / 1024 / 1024:.2f} MB")

rss = get_peak_rss_mb()
if rss:
    print(f"Peak RSS:     {rss:.2f} MB")
else:
    print("RSS Stats:    Not available (Windows requires psutil)")