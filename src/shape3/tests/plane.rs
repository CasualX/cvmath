use super::*;

#[test]
fn test_collinear_points() {
	let pt1 = Point3(0.0, 0.0, 0.0);
	let pt2 = Point3(1.0, 1.0, 1.0);
	let pt3 = Point3(2.0, 2.0, 2.0);

	let plane = Plane3::triangle(pt1, pt2, pt3);
	assert_eq!(plane.normal, Vec3(0.0, 0.0, 0.0));
	assert_eq!(plane.distance, 0.0);
}

#[test]
fn test_outward_normal() {
	let p = Point3(0.0, 0.0, 3.0);
	let plane = Plane3::triangle(p, p + Vec3d::X, p + Vec3d::Y);
	assert_eq!(plane, Plane3::point(Vec3d::Z, p));
	assert_eq!(plane, Plane3(Vec3d::Z, -3.0));
	assert_eq!(-plane, Plane3::triangle(p, p + Vec3d::Y, p + Vec3d::X));
	assert_eq!(plane.distance(p + Vec3d::Z), 1.0);
	assert_eq!(plane.distance(p - Vec3d::Z), -1.0);
	assert!(!plane.inside(p + Vec3d::Z));
	assert!(plane.inside(p));
	assert!(plane.inside(p - Vec3d::Z));
}

#[test]
fn test_axis_intercepts() {
	let plane = Plane3(Vec3(2.0, -3.0, 4.0), -12.0);
	assert_eq!(plane.x_intercept(), Some(6.0));
	assert_eq!(plane.y_intercept(), Some(-4.0));
	assert_eq!(plane.z_intercept(), Some(3.0));

	let ground = Plane3(Vec3::Y, -2.0);
	assert_eq!(ground.x_intercept(), None);
	assert_eq!(ground.y_intercept(), Some(2.0));
	assert_eq!(ground.z_intercept(), None);

	let through_origin = Plane3(Vec3::Z, 0.0);
	assert_eq!(through_origin.x_intercept(), None);
	assert_eq!(through_origin.y_intercept(), None);
	assert_eq!(through_origin.z_intercept(), Some(0.0));
}

#[test]
fn test_intersect_line() {
	let plane = Plane3::point(Vec3::Z, Point3(0.0, 0.0, 2.0));
	let segment = |a, b| Line3(Point3(0.0, 0.0, a), Point3(0.0, 0.0, b));
	assert_eq!(plane.intersect_line(segment(2.0, 4.0)), Some(0.0));
	assert_eq!(plane.intersect_line(segment(0.0, 2.0)), Some(1.0));
	assert_eq!(plane.intersect_line(segment(0.0, 1.0)), Some(2.0));
	assert_eq!(plane.intersect_line(segment(1.0, 0.0)), Some(-1.0));
	assert_eq!(plane.intersect_line(segment(2.0, 2.0)), None);
	for z in [1.0, 2.0] {
		assert_eq!(plane.intersect_line(Line3(Point3(0.0, 0.0, z), Point3(1.0, 1.0, z))), None);
	}
}

#[test]
fn test_trace_both_sides() {
	#[track_caller]
	fn check(dir: f64, pt: f64, side: Option<HitSide>) {
		let plane = Plane3(Vec3::Z, 0.0);
		let ray = Ray3 {
			origin: Point3(0.0, 0.0, pt),
			direction: Vec3(0.0, 0.0, dir),
			distance: Interval(0.0, f64::INFINITY),
		};
		let result = ray.trace(&plane);
		assert_eq!(result.as_ref().map(|hit| hit.side), side);
		if let Some(hit) = result {
			assert_eq!(ray.inside(&plane), hit.side == HitSide::Exit);
			assert_eq!(hit.distance, pt.abs());
			assert_eq!(hit.normal, -ray.direction);
		}
	}

	// Trace towards the plane from both sides.
	check( 1.0, -2.0, Some(HitSide::Exit));
	check(-1.0,  2.0, Some(HitSide::Entry));

	// Trace away from the plane from both sides.
	check( 1.0,  2.0, None);
	check(-1.0, -2.0, None);
}

#[test]
fn test_trace_on_plane() {
	let plane = Plane3(Vec3(0.0, 0.0, 1.0), 0.0);
	let ray = Ray3 {
		origin: Point3(0.0, 0.0, 0.0),
		direction: Vec3(0.0, 0.0, 1.0),
		distance: Interval(0.0, f64::INFINITY),
	};

	let inside = ray.inside(&plane);
	assert_eq!(inside, true);

	let result = ray.trace(&plane);
	assert!(result.is_none()); // No intersection since the ray is on the plane
}

#[test]
fn test_trace_random_planes() {
	let mut rng = urandom::new();

	for _ in 0..1000 {
		// Random plane
		let normal = Vec3(rng.random(), rng.random(), rng.random()).norm();
		let distance = rng.uniform(0.0..10.0);
		let plane = Plane3(normal, -distance);

		// Trace away from the plane: start just outside the plane on the normal side
		let origin = normal * (distance + rng.uniform(0.1..1.0));
		let direction = (normal + Vec3(rng.uniform(-0.5..0.5), rng.uniform(-0.5..0.5), rng.uniform(-0.5..0.5))).norm();
		let mut ray = Ray3 { origin, direction, distance: Interval(0.0, f32::INFINITY) };

		// Should not hit
		let hit = ray.trace(&plane);
		assert!(hit.is_none(), "Ray should not hit the plane when moving away from it");

		// Reverse direction should hit
		ray.direction = -ray.direction;
		let hit = ray.trace(&plane).expect("Ray should hit the plane when moving towards it");

		// Hit point should be on the plane
		let d = plane.distance(hit.point);
		assert!(d.abs() < 1e-4, "Hit point should be on the plane: {d}");
	}
}
