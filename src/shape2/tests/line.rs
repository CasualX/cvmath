use super::*;

#[test]
fn test_trace_random_lines() {
	let mut rng = urandom::new();

	for _ in 0..1000 {
		let start = Point2(rng.uniform(-1.0..1.0), rng.uniform(-1.0..1.0));
		let end = Point2(rng.uniform(-1.0..1.0), rng.uniform(-1.0..1.0));
		let line = Line2(start, end);

		// Skip zero-length lines
		if start.distance(end) < 1e-6 {
			continue;
		}

		let t = rng.uniform(-0.5..1.5);
		let target = lerp(start, end, t);

		let origin = deg(rng.uniform(0.0..360.0)).vec2() * rng.uniform(5.0..10.0);

		// Skip degenerate cases
		if Triangle2::points(start, end, origin).area() < 1e-6 {
			continue;
		}

		let direction = (target - origin).norm();
		let mut ray = Ray2 { origin, direction, distance: Interval(0.0, f64::INFINITY) };
		let hit = ray.trace(&line);

		if t > 0.01 && t < 0.99 {
			assert!(hit.is_some(), "Ray should hit the line: {:?} -> {:?}", ray, line);
			let hit = hit.unwrap();
			let d = line.distance(hit.point);
			assert!(d.abs() < 1e-4, "Hit point should be on the line: {d}");
		}
		else if t < -0.01 || t > 1.01 {
			assert!(hit.is_none(), "Ray should not hit the line: {:?} -> {:?}", ray, line);
		}

		ray.direction = -ray.direction;
		assert!(ray.trace(&line).is_none(), "Ray should not hit the line when moving away");
	}
}

#[test]
fn test_lerp() {
	let line = lerp(
		Line2(Point2(0.0, 0.0), Point2(8.0, 4.0)),
		Line2(Point2(4.0, 8.0), Point2(12.0, 12.0)),
		0.5,
	);
	assert_eq!(line, Line2(Point2(2.0, 4.0), Point2(10.0, 8.0)));
}
