use super::*;

#[test]
fn test_trace_random_bounds() {
	let mut rng = urandom::new();

	for _ in 0..1000 {
		let x1 = rng.uniform(-100.0..100.0).round();
		let y1 = rng.uniform(-100.0..100.0).round();
		let x2 = rng.uniform(-100.0..100.0).round();
		let y2 = rng.uniform(-100.0..100.0).round();
		let bounds = Bounds2(Point2(x1, y1), Point2(x2, y2)).norm();

		// Skip degenerate bounds
		if bounds.area() < 1e-6 {
			continue;
		}

		let tx = rng.uniform(bounds.mins.x..bounds.maxs.x);
		let ty = rng.uniform(bounds.mins.y..bounds.maxs.y);
		let target = Point2(tx, ty);

		let v = deg(rng.uniform(0.0..360.0)).vec2();
		let origin = (v * rng.uniform(200.0..1000.0)).round();

		let direction = (target - origin).norm();
		let mut ray = Ray2 { origin, direction, distance: Interval(0.0, f64::INFINITY) };

		// Trace towards the bounds should hit
		let hit = ray.trace(&bounds);
		assert!(hit.is_some(), "{ray:?} should hit {bounds:?}");

		// Trace away from the bounds should miss
		ray.direction = -ray.direction;
		let hit = ray.trace(&bounds);
		assert!(hit.is_none(), "{ray:?} should miss {bounds:?}");
	}
}
