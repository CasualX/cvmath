use super::*;

#[test]
fn trace_distant_circle() {
	let ray = Ray2(Point2::ZERO, Vec2::X, Interval(0.0, f32::INFINITY));
	let circle = |y| Circle(Point2(10_000.0, y), 1.0);
	assert_eq!(ray.trace(&circle(2.0)), None);
	assert_eq!(ray.trace(&circle(1.0)).unwrap().distance, 10_000.0);
	assert_eq!(ray.trace(&circle(0.0)).unwrap().distance, 9_999.0);
}

#[test]
fn trace_zero_radius() {
	let ray = Ray2(Point2::ZERO, Vec2::X, Interval(0.0, f32::INFINITY));
	assert_eq!(ray.trace(&Circle(Point2(1.0, 0.0), 0.0)), None);
}

#[test]
fn tangent_hit_is_inside() {
	let circle = Circle(Point2::ZERO, 1.0);
	let ray = Ray2(Point2(-2.0, 1.0), Vec2::X, Interval(0.0, f32::INFINITY));
	let hit = ray.trace(&circle).unwrap();
	assert_eq!(hit.point, Point2(0.0, 1.0));
	assert!(circle.inside(hit.point));
	assert!(!circle.inside(Point2(0.0, 1.0f32.next_up())));
}

#[test]
fn zero_radius_contains_center() {
	let circle = Circle(Point2(1.0, 2.0), 0.0);
	assert!(circle.inside(circle.center));
	assert!(!circle.inside(Point2::ZERO));
}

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
