const start = performance.now();

// 1. Capture initial memory state
const initialMem = process.memoryUsage();

// Use process.stdout directly as our stream
const stream = process.stdout;

for (let i = 1; i <= 2000000; i++) {
  // We write the number directly. .write returns 'false' if the
  // buffer is full (this is called "backpressure")
  stream.write(i + "\n");
}

// 2. Capture memory state immediately after the loop
// This shows how much Node.js had to buffer internally
const peakMem = process.memoryUsage();

const end = performance.now();

// Helper to convert bytes to Megabytes
const toMB = (bytes) => (bytes / 1024 / 1024).toFixed(2);

console.log(`\n--- Node.js Streaming Stats ---`);
console.log(`Total time:   ${(end - start).toFixed(4)} ms`);
console.log(
  `Heap Increase: ${toMB(peakMem.heapUsed - initialMem.heapUsed)} MB`,
);
console.log(`Total (RSS):  ${toMB(peakMem.rss)} MB`);
