// What a scene measured (native/docs/scenes): frames a second, the slowest hundredth of the frames and the slowest frame of every `measure`.
//   node scripts/scene-report.mjs <native log> <file of LARP_FRAME_TIMES>
import { readFileSync } from 'node:fs';

const [log, times] = process.argv.slice(2);
if (!log || !times) {
  console.error('node scripts/scene-report.mjs <native log> <file of LARP_FRAME_TIMES>');
  process.exit(2);
}
// A line is the clock in ms at its end, then the length of each frame in microseconds.
const frames = [];
for (const line of readFileSync(times, 'utf8').split('\n')) {
  const [end, ...lengths] = line.trim().split(' ').map(Number);
  let at = end;
  for (const us of lengths.reverse()) {
    frames.push([at, us / 1000]);
    at -= us / 1000;
  }
}
const text = readFileSync(log, 'utf8').replace(/\x1b\[[0-9;]*m/g, '');
const rows = [];
for (const m of text.matchAll(/^(\S+Z).*scene: measure ([^:]+): (\d+) frames in (\d+) ms/gm)) {
  const end = Date.parse(m[1]);
  const slowest = frames.filter(([at]) => at > end - m[4] && at <= end).map(([, ms]) => ms).sort((a, b) => b - a);
  const hundredth = slowest.slice(0, Math.ceil(slowest.length / 100));
  const low = (1000 * hundredth.length) / hundredth.reduce((sum, ms) => sum + ms, 0);
  rows.push({ place: m[2], fps: +((1000 * m[3]) / m[4]).toFixed(1), 'slowest 1 %, fps': +low.toFixed(1), 'slowest frame, ms': +(slowest[0] ?? NaN).toFixed(1) });
}
console.table(rows);
