use super::*;

#[test]
fn test_trace_random_circles() {
	let mut rng = urandom::new();

	for _ in 0..1000 {
		let center = Point2(rng.uniform(-50.0..50.0), rng.uniform(-50.0..50.0)).round();
		let radius = rng.uniform(1.0..50.0).round();
		let circle = Circle { center, radius };
		let bounds = circle.bounds();

		let tx = rng.uniform(bounds.mins.x..bounds.maxs.x);
		let ty = rng.uniform(bounds.mins.y..bounds.maxs.y);
		let target = Point2(tx, ty);

		// Skip points outside the circle
		let distance = target.distance(center);
		if distance + 1e-6 >= radius {
			continue;
		}

		let v = deg(rng.uniform(0.0..360.0)).vec2();
		let origin = (center + v * rng.uniform(200.0..1000.0)).round();

		let direction = (target - origin).norm();
		let mut ray = Ray2 { origin, direction, distance: Interval(0.0, f64::INFINITY) };

		// Trace towards the circle should hit
		let hit = ray.trace(&circle);
		assert!(hit.is_some(), "{ray:?} should hit {circle:?}");

		// Trace away from the circle should miss
		ray.direction = -ray.direction;
		let hit = ray.trace(&circle);
		assert!(hit.is_none(), "{ray:?} should miss {circle:?}");
	}
}

#[test]
fn test_lerp() {
	let circle = lerp(Circle(Point2(1.0, 3.0), 2.0), Circle(Point2(5.0, 7.0), 6.0), 0.5);
	assert_eq!(circle, Circle(Point2(3.0, 5.0), 4.0));
}
