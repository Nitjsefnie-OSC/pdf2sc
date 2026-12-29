// Points, angles, circles and the matrices between the page and the screen (#2). School geometry, y down.
// A matrix is [a, b, c, d, e, f] as a canvas takes it: x' = a x + c y + e, y' = b x + d y + f.
// Original code.

const RAD = Math.PI / 180;

export const distance = (p, q) => Math.hypot(q[0] - p[0], q[1] - p[1]);
export const apply = (m, [x, y]) => [m[0] * x + m[2] * y + m[4], m[1] * x + m[3] * y + m[5]];

// The place on the page, to a hundredth; one beside the page, or that would be rounded off it, comes to its edge.
export const onto = (p, { width, height }) => [width, height].map((most, i) => Math.max(0, Math.min(Math.floor(most * 100) / 100, Math.round(p[i] * 100) / 100)));

export function invert([a, b, c, d, e, f]) {
  const det = a * d - b * c;
  return [d / det, -b / det, -c / det, a / det, (c * f - d * e) / det, (b * e - a * f) / det];
}

// The page turned by `turn` degrees clockwise and drawn `zoom` times as large, with the page's point
// `centre` at the point `at` of the screen.
export function viewMatrix(turn, zoom, centre, at) {
  const [cos, sin] = [Math.cos(turn * RAD) * zoom, Math.sin(turn * RAD) * zoom];
  return [cos, sin, -sin, cos, at[0] - cos * centre[0] + sin * centre[1], at[1] - sin * centre[0] - cos * centre[1]];
}

// Width and height of the upright box around the turned page.
export function turnedSize(width, height, turn) {
  const [cos, sin] = [Math.abs(Math.cos(turn * RAD)), Math.abs(Math.sin(turn * RAD))];
  return [width * cos + height * sin, width * sin + height * cos];
}

// Degrees in (-180, 180], to a hundredth.
export function tidyTurn(degrees) {
  const d = Math.round((((degrees % 360) + 360) % 360) * 100) / 100;
  return d > 180 ? Math.round((d - 360) * 100) / 100 : d;
}

// The turn that makes the line through p and q level or upright, whichever is nearer to the turn now.
export function straighten(p, q, turn) {
  const now = Math.atan2(q[1] - p[1], q[0] - p[0]) / RAD + turn;
  return tidyTurn(turn + Math.round(now / 90) * 90 - now);
}

// {centre, radius} of the circle through three points; null when they are on a line, or nearly so.
export function circle(a, b, c) {
  const [bx, by, cx, cy] = [b[0] - a[0], b[1] - a[1], c[0] - a[0], c[1] - a[1]];
  const cross = 2 * (bx * cy - by * cx);
  const longest = Math.max(distance(a, b), distance(b, c), distance(a, c));
  if (Math.abs(cross) < 0.01 * longest * longest) return null;
  const [bb, cc] = [bx * bx + by * by, cx * cx + cy * cy];
  const [x, y] = [(cy * bb - by * cc) / cross, (bx * cc - cx * bb) / cross];
  return { centre: [a[0] + x, a[1] + y], radius: Math.hypot(x, y) };
}

// Three points of the circle that has p and q at its two sides; the third one where `fine` allows it, or null.
export function around(p, q, fine) {
  const [x, y, dx, dy] = [(p[0] + q[0]) / 2, (p[1] + q[1]) / 2, (q[0] - p[0]) / 2, (q[1] - p[1]) / 2];
  const third = [[x - dy, y + dx], [x + dy, y - dx]].find(fine);
  return third ? [p, q, third] : null;
}

// The angle at `corner` between the sides to p and q, 0 to 180 degrees.
export function angle(corner, p, q) {
  const [ax, ay, bx, by] = [p[0] - corner[0], p[1] - corner[1], q[0] - corner[0], q[1] - corner[1]];
  return Math.abs(Math.atan2(ax * by - ay * bx, ax * bx + ay * by)) / RAD;
}

export function toSegment(p, a, b) {
  const [dx, dy] = [b[0] - a[0], b[1] - a[1]];
  const t = Math.max(0, Math.min(1, ((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / (dx * dx + dy * dy || 1)));
  return distance(p, [a[0] + t * dx, a[1] + t * dy]);
}

// The circle that fits a ring of points best, by least squares (Kasa): {centre, radius}, or null. Each place of a coarse grid is
// a little off, and a circle through three of them is farther off than all of them together (#201).
export function bestCircle(ring) {
  const n = ring.length;
  const mean = [0, 1].map((k) => ring.reduce((sum, p) => sum + p[k], 0) / n);
  let [uu, vv, uv, uz, vz] = [0, 0, 0, 0, 0];
  for (const p of ring) {
    const [u, v] = [p[0] - mean[0], p[1] - mean[1]];
    const z = u * u + v * v;
    [uu, vv, uv, uz, vz] = [uu + u * u, vv + v * v, uv + u * v, uz + u * z, vz + v * z];
  }
  const cross = 2 * (uu * vv - uv * uv);
  if (!(cross > 1e-9)) return null;
  const [a, b] = [(uz * vv - vz * uv) / cross, (vz * uu - uz * uv) / cross];
  return { centre: [mean[0] + a, mean[1] + b], radius: Math.sqrt(a * a + b * b + (uu + vv) / n) };
}
