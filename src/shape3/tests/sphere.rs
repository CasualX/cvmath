use super::*;

#[test]
fn trace_distant_sphere() {
	let ray = Ray3(Point3::ZERO, Vec3::X, Interval(0.0, f32::INFINITY));
	let sphere = |y| Sphere(Point3(10_000.0, y, 0.0), 1.0);
	assert_eq!(ray.trace(&sphere(2.0)), None);
	assert_eq!(ray.trace(&sphere(1.0)).unwrap().distance, 10_000.0);
	assert_eq!(ray.trace(&sphere(0.0)).unwrap().distance, 9_999.0);
}

#[test]
fn trace_zero_radius() {
	let ray = Ray3(Point3::ZERO, Vec3::X, Interval(0.0, f32::INFINITY));
	assert_eq!(ray.trace(&Sphere(Point3(1.0, 0.0, 0.0), 0.0)), None);
}

#[test]
fn tangent_hit_is_inside() {
	let sphere = Sphere(Point3::ZERO, 1.0);
	let ray = Ray3(Point3(-2.0, 0.0, 1.0), Vec3::X, Interval(0.0, f32::INFINITY));
	let hit = ray.trace(&sphere).unwrap();
	assert_eq!(hit.point, Point3(0.0, 0.0, 1.0));
	assert!(sphere.inside(hit.point));
	assert!(!sphere.inside(Point3(0.0, 0.0, 1.0f32.next_up())));
}

#[test]
fn zero_radius_contains_center() {
	let sphere = Sphere(Point3(1.0, 2.0, 3.0), 0.0);
	assert!(sphere.inside(sphere.center));
	assert!(!sphere.inside(Point3::ZERO));
}

#[test]
fn trace_outside() {
	let sphere = Sphere(Point3(0.0, 0.0, 0.0), 1.0);
	let ray = Ray3 {
		origin: Point3(0.0, 0.0, 2.0),
		direction: Vec3(0.0, 0.0, -1.0),
		distance: Interval(0.0, f64::INFINITY),
	};

	let inside = ray.inside(&sphere);
	let result = ray.trace(&sphere);
	assert_eq!(inside, false);
	assert!(result.is_some());

	let result = ray.trace(&sphere);
	assert!(result.is_some());
	assert_eq!(result.unwrap().distance, 1.0);
}

#[test]
fn trace_inside() {
	let sphere = Sphere(Point3(0.0, 0.0, 0.0), 10.0);
	let ray = Ray3 {
		origin: Point3(0.0, -5.0, 0.0),
		direction: Vec3(0.0, 1.0, 0.0),
		distance: Interval(0.0, f64::INFINITY),
	};

	let inside = ray.inside(&sphere);
	let result = ray.trace(&sphere);
	assert_eq!(inside, true);
	assert!(result.is_some());

	let result = ray.trace(&sphere);
	assert!(result.is_some());
	assert_eq!(result.unwrap().distance, 15.0);
}

#[test]
fn ray_hits_off_center() {
	let ray = Ray3 {
		origin: Point3(0.5, 0.0, -5.0),
		direction: Vec3(0.0, 0.0, 1.0),
		distance: Interval(0.0, f64::INFINITY),
	};
	let sphere = Sphere { center: Point3::ZERO, radius: 1.0 };
	let result = ray.trace(&sphere);
	assert!(result.is_some());
}
