use super::*;

#[test]
fn test_intersection_beyond_endpoints() {
	let line1 = Line2(Point2(0.0, 2.0), Point2(1.0, 2.0));
	let line2 = Line2(Point2(3.0, 0.0), Point2(3.0, 1.0));
	assert_eq!(line1.intersect(line2), None);
	assert_eq!(line1.plane().intersect(line2.plane()), Some(Point2(3.0, 2.0)));
	let longer = Line2(line1.start, Point2(4.0, 2.0));
	assert_eq!(longer.intersect(line2), None);
	assert_eq!(line2.intersect(longer), None);
}

#[test]
fn test_closed_segment_intersections() {
	#[track_caller]
	fn check(a: Line2d, b: Line2d, expected: Option<Point2d>) {
		for lhs in [a, Line2(a.end, a.start)] {
			for rhs in [b, Line2(b.end, b.start)] {
				assert_eq!(lhs.intersect(rhs), expected);
				assert_eq!(rhs.intersect(lhs), expected);
			}
		}
	}

	let a = Point2(0.0, 4.0);
	let b = Point2(2.0, 2.0);
	let c = Point2(4.0, 0.0);
	let d = Point2(6.0, -2.0);
	let segment = Line2(a, c);
	check(segment, Line2(Point2(0.0, 0.0), Point2(4.0, 4.0)), Some(b));
	check(segment, Line2(b, Point2(2.0, 5.0)), Some(b));
	check(segment, Line2(c, Point2(4.0, 4.0)), Some(c));

	// Parallel segments never cross, even when they share an endpoint.
	check(segment, Line2(c, d), None);
	check(segment, Line2(b, d), None);
	check(segment, Line2(b, c), None);
	check(segment, segment, None);
	check(Line2(a, b), Line2(c, d), None);

	check(segment, Line2(b, b), None);
	check(segment, Line2(a, a), None);
	check(Line2(a, a), Line2(a, a), None);
}

#[test]
fn test_intersect_translation() {
	let a = Line2(Point2(0.0, 0.0), Point2(2.0, 2.0));
	let b = Line2(Point2(0.0, 2.0), Point2(2.0, 0.0));
	let offset = Vec2(-4.0, 7.0);
	let moved_a = Line2(a.start + offset, a.end + offset);
	let moved_b = Line2(b.start + offset, b.end + offset);
	assert_eq!(moved_a.intersect(moved_b), Some(a.intersect(b).unwrap() + offset));
	assert_eq!(a.intersect(moved_a), None);
}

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
