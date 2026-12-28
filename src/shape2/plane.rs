use super::*;

/// Plane2 shape.
///
/// An oriented line in 2D perpendicular to `normal`.
///
/// With a unit normal, `distance` is the signed distance from the line to the origin.
/// It's positive when the origin is outside (as shown), negative when inside,
/// and zero when the origin lies on the line.
/// The closest point on the line to the origin is `origin - normal * distance`.
///
/// <!--PLANE2--><svg width="440" height="214" viewBox="0 0 440 214" preserveAspectRatio="xMidYMid meet" font-family="monospace" xmlns="http://www.w3.org/2000/svg"><polyline points="12.0 113.5 428.0 165.5 428.0 204.0 12.0 204.0" fill="currentColor" fill-opacity="0.08" /><line x1="12" y1="113.543785" x2="428" y2="165.5438" stroke="currentColor" stroke-width="1.5" /><text x="30" y="81" fill="currentColor">outside</text><text x="30" y="171" fill="currentColor">inside</text><path fill="none" d="M323.8349 152.52315 L328.54822 114.81659 M330.40872 120.088066 L328.54822 114.81659 L325.44736 119.46789" stroke="currentColor" stroke-width="1.5" /><text x="337.54822" y="119.81659" fill="currentColor">normal</text><polyline points="117.4 126.7 118.9 114.8 130.8 116.3" stroke="grey" fill="none" /><path fill="none" d="M142 27 L129.34845 128.21234 M125.2553 116.6151 L129.34845 128.21234 L136.17036 117.97948" stroke="currentColor" /><circle cx="142" cy="27" r="3" fill="currentColor" /><circle cx="129.34845" cy="128.21234" r="3" fill="currentColor" /><text x="154" y="32" fill="currentColor">origin</text><text x="147.67422" y="82.60617" fill="currentColor" font-size="14">−normal * distance</text><text x="141.34845" y="161.21234" fill="currentColor">closest point</text></svg>
#[derive(Copy, Clone, Debug, Default, Eq, PartialEq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[repr(C)]
pub struct Plane2<T> {
	/// The outward normal. Use a unit vector for distances, projections and ray hits.
	pub normal: Vec2<T>,
	/// The signed offset in the line equation `normal.dot(point) + distance = 0`.
	pub distance: T,
}

/// Plane2 constructor.
#[allow(non_snake_case)]
#[inline]
pub const fn Plane2<T>(normal: Vec2<T>, distance: T) -> Plane2<T> {
	Plane2 { normal, distance }
}

#[cfg(feature = "dataview")]
unsafe impl<T: dataview::Pod> dataview::Pod for Plane2<T> {}

impl<T> Plane2<T> {
	/// Constructs a new plane.
	#[inline]
	pub const fn new(normal: Vec2<T>, distance: T) -> Plane2<T> {
		Plane2 { normal, distance }
	}

	/// Constructs a plane through `pt`.
	///
	/// Use a unit normal for distances and projections.
	#[inline]
	pub fn point(normal: Vec2<T>, pt: Point2<T>) -> Plane2<T> where T: Float {
		let distance = -normal.dot(pt);
		Plane2 { normal, distance }
	}

	/// Constructs the infinite line directed from `pt1` to `pt2`.
	///
	/// See [`Line2::plane`] for more information.
	#[inline]
	pub fn line(pt1: Point2<T>, pt2: Point2<T>) -> Plane2<T> where T: Float {
		let normal = (pt2 - pt1).cw().norm();
		Self::point(normal, pt1)
	}
}

impl<T: ops::Neg> ops::Neg for Plane2<T> {
	type Output = Plane2<T::Output>;

	#[inline]
	fn neg(self) -> Plane2<T::Output> {
		Plane2 {
			normal: -self.normal,
			distance: -self.distance,
		}
	}
}

impl<T: Float> Plane2<T> {
	/// Returns the signed distance to the point, negative inside and positive outside.
	#[inline]
	pub fn distance(self, pt: Point2<T>) -> T {
		self.normal.dot(pt) + self.distance
	}

	/// Projects the point onto the line.
	#[inline]
	pub fn project(self, pt: Point2<T>) -> Point2<T> {
		pt - self.normal * self.distance(pt)
	}

	/// Computes the y coordinate where the plane intercepts the Y axis.
	///
	/// Returns none if the plane is parallel with the Y axis.
	#[inline]
	pub fn y_intercept(self) -> Option<T> {
		if self.normal.y == T::ZERO {
			return None;
		}
		Some(-self.distance / self.normal.y)
	}

	/// Computes the x coordinate where the plane intercepts the X axis.
	///
	/// Returns none if the plane is parallel with the X axis.
	#[inline]
	pub fn x_intercept(self) -> Option<T> {
		if self.normal.x == T::ZERO {
			return None;
		}
		Some(-self.distance / self.normal.x)
	}

	/// Returns the parameter `u` where `segment.start + segment.delta() * u` meets this plane.
	///
	/// The parameter is unclamped. The intersection lies on the closed segment
	/// exactly when `0 <= u <= 1`. Returns `None` if there is no unique parameter.
	///
	/// Here the plane crosses the segment three quarters of the way from
	/// `start` to `end`, so `u = 0.75`.
	///
	/// <!--PLANE2_INTERSECT_LINE--><svg width="440" height="280" viewBox="0 0 440 280" preserveAspectRatio="xMidYMid meet" font-family="monospace" xmlns="http://www.w3.org/2000/svg"><polyline points="116.0 50.0 116.0 250.0" fill="none" stroke="currentColor" stroke-opacity="0.28" stroke-dasharray="4.0, 4.0" /><polyline points="36.0 210.0 156.0 210.0 156.0 250.0" fill="none" stroke="currentColor" stroke-opacity="0.28" stroke-dasharray="4.0, 4.0" /><polyline points="36.0 50.0 316.0 50.0 316.0 250.0" fill="none" stroke="currentColor" stroke-opacity="0.28" stroke-dasharray="4.0, 4.0" /><polyline points="36.0 90.0 276.0 90.0 276.0 250.0" fill="none" stroke="red" stroke-opacity="0.28" stroke-dasharray="4.0, 4.0" /><path fill="none" d="M36 250 L406 250 M398 254 L406 250 L398 246" stroke="grey" /><path fill="none" d="M36 250 L36 10 M40 18 L36 10 L32 18" stroke="grey" /><text x="414" y="255" fill="currentColor">x</text><text x="46" y="18" fill="currentColor">y</text><text x="20" y="268" fill="currentColor" font-size="12">0</text><line x1="76" y1="250" x2="76" y2="254" stroke="grey" /><text x="72" y="268" fill="currentColor" font-size="12">1</text><line x1="116" y1="250" x2="116" y2="254" stroke="grey" /><text x="112" y="268" fill="currentColor" font-size="12">2</text><line x1="156" y1="250" x2="156" y2="254" stroke="grey" /><text x="152" y="268" fill="currentColor" font-size="12">3</text><line x1="196" y1="250" x2="196" y2="254" stroke="grey" /><text x="192" y="268" fill="currentColor" font-size="12">4</text><line x1="236" y1="250" x2="236" y2="254" stroke="grey" /><text x="232" y="268" fill="currentColor" font-size="12">5</text><line x1="276" y1="250" x2="276" y2="254" stroke="grey" /><text x="272" y="268" fill="currentColor" font-size="12">6</text><line x1="316" y1="250" x2="316" y2="254" stroke="grey" /><text x="312" y="268" fill="currentColor" font-size="12">7</text><line x1="356" y1="250" x2="356" y2="254" stroke="grey" /><text x="352" y="268" fill="currentColor" font-size="12">8</text><line x1="36" y1="210" x2="32" y2="210" stroke="grey" /><text x="20" y="214" fill="currentColor" font-size="12">1</text><line x1="36" y1="170" x2="32" y2="170" stroke="grey" /><text x="20" y="174" fill="currentColor" font-size="12">2</text><line x1="36" y1="130" x2="32" y2="130" stroke="grey" /><text x="20" y="134" fill="currentColor" font-size="12">3</text><line x1="36" y1="90" x2="32" y2="90" stroke="grey" /><text x="20" y="94" fill="currentColor" font-size="12">4</text><line x1="36" y1="50" x2="32" y2="50" stroke="grey" /><text x="20" y="54" fill="currentColor" font-size="12">5</text><line x1="36" y1="30" x2="396" y2="120" stroke="currentColor" stroke-width="1.5" /><polyline points="109.2 48.3 110.9 41.5 117.7 43.2" stroke="grey" fill="none" /><path fill="none" d="M116 50 L120.85071 30.597153 M122.063385 36.054203 L120.85071 30.597153 L117.21268 34.841526" stroke="currentColor" stroke-width="1.5" /><text x="94.85071" y="25.597153" fill="currentColor">plane</text><line x1="156" y1="210" x2="276" y2="90" stroke="red" stroke-width="2" /><line x1="276" y1="90" x2="316" y2="50" stroke="currentColor" stroke-width="1.5" /><circle cx="156" cy="210" r="2.5" fill="currentColor" /><circle cx="316" cy="50" r="2.5" fill="currentColor" /><circle cx="276" cy="90" r="4" fill="red" /><text x="255" y="69" fill="red" font-size="14">(6,4)</text><text x="165" y="220" fill="currentColor">start</text><text x="325" y="55" fill="currentColor">end</text><text x="162" y="115" fill="red">u = 0.75</text></svg>
	///
	/// ```
	/// use cvmath::{Line2, Plane2, Point2, Vec2};
	///
	/// let plane = Plane2::point(Vec2(1.0, 4.0).norm(), Point2(2.0, 5.0));
	/// let segment = Line2(Point2(3.0, 1.0), Point2(7.0, 5.0));
	/// let u: f32 = plane.intersect_line(segment).unwrap();
	/// assert_eq!(u, 0.75);
	/// assert_eq!(segment.start + segment.delta() * u, Point2(6.0, 4.0));
	/// ```
	#[inline]
	pub fn intersect_line(self, segment: Line2<T>) -> Option<T> {
		let denom = self.normal.dot(segment.delta());
		if denom == T::ZERO {
			return None;
		}
		Some(-self.distance(segment.start) / denom)
	}

	/// Returns the point where two planes intersect.
	///
	/// Returns `None` for parallel or coincident planes, or if either normal is zero.
	///
	/// The arrows show the outward normals at the points used to construct the planes.
	///
	/// <!--PLANE2_INTERSECT--><svg width="440" height="280" viewBox="0 0 440 280" preserveAspectRatio="xMidYMid meet" font-family="monospace" xmlns="http://www.w3.org/2000/svg"><polyline points="116.0 170.0 116.0 250.0" fill="none" stroke="currentColor" stroke-opacity="0.28" stroke-dasharray="4.0, 4.0" /><polyline points="36.0 170.0 276.0 170.0 276.0 250.0" fill="none" stroke="currentColor" stroke-opacity="0.28" stroke-dasharray="4.0, 4.0" /><polyline points="36.0 130.0 196.0 130.0 196.0 250.0" fill="none" stroke="red" stroke-opacity="0.28" stroke-dasharray="4.0, 4.0" /><path fill="none" d="M36 250 L406 250 M398 254 L406 250 L398 246" stroke="grey" /><path fill="none" d="M36 250 L36 10 M40 18 L36 10 L32 18" stroke="grey" /><text x="414" y="255" fill="currentColor">x</text><text x="46" y="18" fill="currentColor">y</text><text x="20" y="268" fill="currentColor" font-size="12">0</text><line x1="76" y1="250" x2="76" y2="254" stroke="grey" /><text x="72" y="268" fill="currentColor" font-size="12">1</text><line x1="116" y1="250" x2="116" y2="254" stroke="grey" /><text x="112" y="268" fill="currentColor" font-size="12">2</text><line x1="156" y1="250" x2="156" y2="254" stroke="grey" /><text x="152" y="268" fill="currentColor" font-size="12">3</text><line x1="196" y1="250" x2="196" y2="254" stroke="grey" /><text x="192" y="268" fill="currentColor" font-size="12">4</text><line x1="236" y1="250" x2="236" y2="254" stroke="grey" /><text x="232" y="268" fill="currentColor" font-size="12">5</text><line x1="276" y1="250" x2="276" y2="254" stroke="grey" /><text x="272" y="268" fill="currentColor" font-size="12">6</text><line x1="316" y1="250" x2="316" y2="254" stroke="grey" /><text x="312" y="268" fill="currentColor" font-size="12">7</text><line x1="356" y1="250" x2="356" y2="254" stroke="grey" /><text x="352" y="268" fill="currentColor" font-size="12">8</text><line x1="36" y1="210" x2="32" y2="210" stroke="grey" /><text x="20" y="214" fill="currentColor" font-size="12">1</text><line x1="36" y1="170" x2="32" y2="170" stroke="grey" /><text x="20" y="174" fill="currentColor" font-size="12">2</text><line x1="36" y1="130" x2="32" y2="130" stroke="grey" /><text x="20" y="134" fill="currentColor" font-size="12">3</text><line x1="36" y1="90" x2="32" y2="90" stroke="grey" /><text x="20" y="94" fill="currentColor" font-size="12">4</text><line x1="36" y1="50" x2="32" y2="50" stroke="grey" /><text x="20" y="54" fill="currentColor" font-size="12">5</text><line x1="36" y1="210" x2="396" y2="30" stroke="currentColor" stroke-width="1.5" /><polyline points="122.3 166.9 119.1 160.6 112.9 163.7" stroke="grey" fill="none" /><path fill="none" d="M116 170 L107.055725 152.11145 M111.52786 155.46556 L107.055725 152.11145 L107.055725 157.70161" stroke="currentColor" stroke-width="1.5" /><text x="81.055725" y="147.11145" fill="currentColor">plane1</text><line x1="36" y1="50" x2="396" y2="230" stroke="currentColor" stroke-width="1.5" /><polyline points="269.7 166.9 272.9 160.6 279.1 163.7" stroke="grey" fill="none" /><path fill="none" d="M276 170 L284.94427 152.11145 M284.94427 157.70161 L284.94427 152.11145 L280.47217 155.46556" stroke="currentColor" stroke-width="1.5" /><text x="258.94427" y="147.11145" fill="currentColor">plane2</text><circle cx="195.99998" cy="130" r="4" fill="red" /><text x="174.99998" y="109" fill="red" font-size="14">(4,3)</text></svg>
	///
	/// ```
	/// use cvmath::{Plane2, Point2, Vec2};
	///
	/// let plane1 = Plane2::point(Vec2(-1.0, 2.0).norm(), Point2(2.0, 2.0));
	/// let plane2 = Plane2::point(Vec2(1.0, 2.0).norm(), Point2(6.0, 2.0));
	/// let point = plane1.intersect(plane2).unwrap();
	/// assert!(point.all_close(Point2(4.0, 3.0)));
	/// ```
	#[inline]
	pub fn intersect(self, rhs: Plane2<T>) -> Option<Point2<T>> {
		let det = self.normal.cross(rhs.normal);
		if det == T::ZERO {
			return None;
		}

		let a1 = self.normal.x;
		let b1 = self.normal.y;
		let c1 = -self.distance;

		let a2 = rhs.normal.x;
		let b2 = rhs.normal.y;
		let c2 = -rhs.distance;

		let x = (b2 * c1 - b1 * c2) / det;
		let y = (a1 * c2 - a2 * c1) / det;

		Some(Point2(x, y))
	}
}

//----------------------------------------------------------------

/// The hit normal opposes the incoming ray.
/// It equals `plane.normal` on entry and `-plane.normal` on exit.
impl<T: Float> Trace2<T> for Plane2<T> {
	/// Returns whether `pt` lies in the negative half-space or on the boundary.
	#[inline]
	fn inside(&self, pt: Point2<T>) -> bool {
		self.distance(pt) <= T::ZERO
	}

	fn trace(&self, ray: &Ray2<T>) -> Option<Hit2<T>> {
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

		Some(Hit2 { point, distance, normal, index: 0, side })
	}
}
