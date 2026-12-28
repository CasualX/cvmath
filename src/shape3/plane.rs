use super::*;

/// Plane3 shape.
///
/// An oriented infinite plane in 3D, given by `normal.dot(p) + distance = 0`.
///
/// The normal points out of the solid half-space. Points with `distance(pt) <= 0`
/// are inside, including the boundary. Negating the plane swaps the two sides.
/// For example, `Plane3(Vec3::Y, 0.0)` represents solid ground at and below `y = 0`.
#[derive(Copy, Clone, Debug, Default, Eq, PartialEq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[repr(C)]
pub struct Plane3<T> {
	/// The outward normal. Use a unit vector for distances, projections and ray hits.
	pub normal: Vec3<T>,
	/// The signed offset in the plane equation.
	pub distance: T,
}

/// Plane3 constructor.
#[allow(non_snake_case)]
#[inline]
pub const fn Plane3<T>(normal: Vec3<T>, distance: T) -> Plane3<T> {
	Plane3 { normal, distance }
}

#[cfg(feature = "dataview")]
unsafe impl<T: dataview::Pod> dataview::Pod for Plane3<T> {}

impl<T> Plane3<T> {
	/// Constructs a new plane.
	#[inline]
	pub const fn new(normal: Vec3<T>, distance: T) -> Plane3<T> {
		Plane3 { normal, distance }
	}

	/// Constructs a plane through `pt`. Use a unit normal for distances and projections.
	#[inline]
	pub fn point(normal: Vec3<T>, pt: Point3<T>) -> Plane3<T> where T: Float {
		let distance = -normal.dot(pt);
		Plane3 { normal, distance }
	}

	/// Constructs a plane through three points with outward normal given by the right-hand rule.
	///
	/// If the points are collinear, the plane normal is zero.
	#[inline]
	pub fn triangle(pt1: Point3<T>, pt2: Point3<T>, pt3: Point3<T>) -> Plane3<T> where T: Float {
		Triangle3::points(pt1, pt2, pt3).plane()
	}
}

impl<T: ops::Neg> ops::Neg for Plane3<T> {
	type Output = Plane3<T::Output>;

	#[inline]
	fn neg(self) -> Plane3<T::Output> {
		Plane3 {
			normal: -self.normal,
			distance: -self.distance,
		}
	}
}

impl<T: Float> Plane3<T> {
	/// Returns the signed distance to the point, negative inside and positive outside.
	///
	/// ```
	/// use cvmath::{Plane3, Point3, Vec3};
	///
	/// let plane = Plane3(Vec3(0.0, 0.0, 1.0), 0.0);
	/// let pt = Point3(20.0, 10.0, 4.0);
	/// assert_eq!(plane.distance(pt), 4.0);
	/// ```
	#[inline]
	pub fn distance(self, pt: Point3<T>) -> T {
		self.normal.dot(pt) + self.distance
	}

	/// Returns the projection of a point onto the plane.
	///
	/// ```
	/// use cvmath::{Plane3, Point3, Vec3};
	///
	/// let plane = Plane3(Vec3(0.0, 0.0, 1.0), 0.0);
	/// let pt = Point3(20.0, 10.0, 4.0);
	/// assert_eq!(plane.project(pt), Point3(20.0, 10.0, 0.0));
	/// ```
	#[inline]
	pub fn project(self, pt: Point3<T>) -> Point3<T> {
		pt - self.normal * self.distance(pt)
	}

	/// Returns the x coordinate where the plane intersects the X axis.
	///
	/// Returns `None` if the plane is parallel to or contains the X axis.
	#[inline]
	pub fn x_intercept(self) -> Option<T> {
		if self.normal.x == T::ZERO {
			return None;
		}
		Some(-self.distance / self.normal.x)
	}

	/// Returns the y coordinate where the plane intersects the Y axis.
	///
	/// Returns `None` if the plane is parallel to or contains the Y axis.
	#[inline]
	pub fn y_intercept(self) -> Option<T> {
		if self.normal.y == T::ZERO {
			return None;
		}
		Some(-self.distance / self.normal.y)
	}

	/// Returns the z coordinate where the plane intersects the Z axis.
	///
	/// Returns `None` if the plane is parallel to or contains the Z axis.
	#[inline]
	pub fn z_intercept(self) -> Option<T> {
		if self.normal.z == T::ZERO {
			return None;
		}
		Some(-self.distance / self.normal.z)
	}

	/// Returns the parameter `u` where `segment.start + segment.delta() * u` meets this plane.
	///
	/// The parameter is unclamped. The intersection lies on the closed segment
	/// exactly when `0 <= u <= 1`. Returns `None` if there is no unique parameter.
	///
	/// ```
	/// use cvmath::{Line3, Plane3, Point3, Vec3};
	///
	/// let plane = Plane3(Vec3::Z, -3.0);
	/// let segment = Line3(Point3(1.0, 2.0, 0.0), Point3(5.0, 6.0, 4.0));
	/// let u = plane.intersect_line(segment).unwrap();
	/// assert_eq!(u, 0.75);
	/// assert_eq!(segment.start + segment.delta() * u, Point3(4.0, 5.0, 3.0));
	/// ```
	#[inline]
	pub fn intersect_line(self, segment: Line3<T>) -> Option<T> {
		let denom = self.normal.dot(segment.delta());
		if denom == T::ZERO {
			return None;
		}
		Some(-self.distance(segment.start) / denom)
	}
}

//----------------------------------------------------------------

/// The hit normal opposes the incoming ray.
/// It equals `plane.normal` on entry and `-plane.normal` on exit.
impl<T: Float> Trace3<T> for Plane3<T> {
	/// Returns whether `pt` lies in the negative half-space or on the boundary.
	#[inline]
	fn inside(&self, pt: Point3<T>) -> bool {
		self.distance(pt) <= T::ZERO
	}

	fn trace(&self, ray: &Ray3<T>) -> Option<Hit3<T>> {
		let denom = self.normal.dot(ray.direction);

		// If denom is zero, the ray is parallel to the plane
		if denom == T::ZERO {
			return None;
		}

		// Compute the intersection distance along the ray
		let distance = -self.distance(ray.origin) / denom;
		if !(distance > ray.distance.min && distance <= ray.distance.max) {
			return None;
		}

		let point = ray.at(distance);

		let (normal, side) = if denom < T::ZERO {
			(self.normal, HitSide::Entry)
		}
		else {
			(-self.normal, HitSide::Exit)
		};

		Some(Hit3 { point, distance, normal, index: 0, side })
	}
}
