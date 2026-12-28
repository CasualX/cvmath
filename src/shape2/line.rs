use super::*;

/// Line2 shape.
///
/// A closed line segment from `start` to `end`, including both endpoints.
///
/// Use [`Line2::plane`] for the infinite line through these points.
#[derive(Copy, Clone, Debug, Default, Eq, PartialEq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[repr(C)]
pub struct Line2<T> {
	pub start: Point2<T>,
	pub end: Point2<T>,
}

/// Line2 constructor.
#[allow(non_snake_case)]
#[inline]
pub const fn Line2<T>(start: Point2<T>, end: Point2<T>) -> Line2<T> {
	Line2 { start, end }
}

specialized_type!(Line2, Line2f, f32, start: Point2f, end: Point2f);
specialized_type!(Line2, Line2d, f64, start: Point2d, end: Point2d);
specialized_type!(Line2, Line2i, i32, start: Point2i, end: Point2i);

#[cfg(feature = "dataview")]
unsafe impl<T: dataview::Pod> dataview::Pod for Line2<T> {}

impl<T> Line2<T> {
	/// Constructs a closed line segment.
	#[inline]
	pub const fn new(start: Point2<T>, end: Point2<T>) -> Line2<T> {
		Line2 { start, end }
	}

	/// Returns the segments from `start` to `pt` and from `pt` to `end`.
	/// The dashed line shows the original segment. `pt` can lie outside that segment.
	///
	/// <!--LINE2_PINCH--><svg width="400" height="160" viewBox="0 0 400 160" preserveAspectRatio="xMidYMid meet" font-family="monospace" xmlns="http://www.w3.org/2000/svg"><line x1="40" y1="125" x2="360" y2="95" stroke="grey" stroke-dasharray="5.0, 5.0" /><line x1="40" y1="125" x2="180" y2="30" stroke="red" stroke-width="1.5" /><text x="82" y="55.5" fill="red">first</text><line x1="180" y1="30" x2="360" y2="95" stroke="red" stroke-width="1.5" /><text x="242" y="40.5" fill="red">second</text><circle cx="40" cy="125" r="2.5" fill="currentColor" /><circle cx="360" cy="95" r="2.5" fill="currentColor" /><circle cx="180" cy="30" r="3.5" fill="red" /><text x="20" y="147" fill="currentColor">start</text><text x="348" y="117" fill="currentColor">end</text><text x="170" y="18" fill="currentColor">pt</text></svg>
	#[inline]
	pub const fn pinch(self, pt: Point2<T>) -> (Line2<T>, Line2<T>) where T: Copy {
		let Line2 { start, end } = self;
		(Line2(start, pt), Line2(pt, end))
	}

	/// Returns the displacement vector `end - start`.
	///
	/// <!--LINE2_DELTA--><svg width="400" height="150" viewBox="0 0 400 150" preserveAspectRatio="xMidYMid meet" font-family="monospace" xmlns="http://www.w3.org/2000/svg"><polyline points="40.0 115.0 320.0 115.0 320.0 25.0" fill="none" stroke="grey" stroke-dasharray="5.0, 5.0" /><path fill="none" d="M40 115 L320 25 M313.6078 31.25619 L320 25 L311.15973 23.63996" stroke="red" stroke-width="1.5" /><circle cx="40" cy="115" r="2.5" fill="currentColor" /><circle cx="320" cy="25" r="2.5" fill="currentColor" /><text x="20" y="137" fill="currentColor">start</text><text x="329" y="30" fill="currentColor">end</text><text x="156" y="54" fill="red">delta</text><text x="150" y="137" fill="currentColor" font-size="14">delta.x</text><text x="329" y="75" fill="currentColor" font-size="14">delta.y</text></svg>
	#[inline]
	pub fn delta(self) -> Vec2<T> where T: ops::Sub<Output = T> {
		self.end - self.start
	}
}

impl<T: Scalar> Line2<T> {
	/// Returns the smallest axis-aligned rectangle containing the segment.
	///
	/// <!--LINE2_BOUNDS--><svg width="400" height="170" viewBox="0 0 400 170" preserveAspectRatio="xMidYMid meet" font-family="monospace" xmlns="http://www.w3.org/2000/svg"><rect x="55" y="30" width="290" height="110" stroke="red" fill="red" fill-opacity="0.08" /><line x1="55" y1="30" x2="345" y2="140" stroke="currentColor" stroke-width="1.5" /><circle cx="55" cy="30" r="2.5" fill="currentColor" /><circle cx="345" cy="140" r="2.5" fill="currentColor" /><text x="31" y="20" fill="currentColor">start</text><text x="330" y="161" fill="currentColor">end</text><circle cx="55" cy="140" r="3" fill="red" /><circle cx="345" cy="30" r="3" fill="red" /><text x="37" y="161" fill="red">mins</text><text x="327" y="20" fill="red">maxs</text></svg>
	#[inline]
	pub fn bounds(&self) -> Bounds2<T> {
		let (mins, maxs) = self.start.min_max(self.end);
		Bounds2 { mins, maxs }
	}
}

impl<T: Float> Line2<T> {
	/// Returns the closest point on the segment to `pt`.
	/// If the perpendicular projection falls outside the segment, this returns the nearer endpoint.
	///
	/// <!--LINE2_PROJECT--><svg width="400" height="195" viewBox="0 0 400 195" preserveAspectRatio="xMidYMid meet" font-family="monospace" xmlns="http://www.w3.org/2000/svg"><line x1="40" y1="160" x2="360" y2="80" stroke="currentColor" stroke-width="1.5" /><circle cx="40" cy="160" r="2.5" fill="currentColor" /><circle cx="360" cy="80" r="2.5" fill="currentColor" /><text x="20" y="182" fill="currentColor">start</text><text x="348" y="102" fill="currentColor">end</text><polyline points="188.4 122.9 185.4 111.3 197.1 108.4" stroke="grey" fill="none" /><line x1="175" y1="20" x2="200" y2="120" stroke="grey" stroke-dasharray="5.0, 5.0" /><circle cx="200" cy="120" r="4" fill="red" /><text x="185" y="144" fill="red">result</text><circle cx="175" cy="20" r="2.5" fill="currentColor" /><text x="184" y="24" fill="currentColor">pt</text></svg>
	#[inline]
	pub fn project(self, pt: Point2<T>) -> Point2<T> {
		self.start + (pt - self.start).project_sat(self.delta())
	}

	/// Returns the distance from `pt` to the closest point on the segment.
	///
	/// <!--LINE2_DISTANCE--><svg width="400" height="195" viewBox="0 0 400 195" preserveAspectRatio="xMidYMid meet" font-family="monospace" xmlns="http://www.w3.org/2000/svg"><line x1="40" y1="160" x2="360" y2="80" stroke="currentColor" stroke-width="1.5" /><circle cx="40" cy="160" r="2.5" fill="currentColor" /><circle cx="360" cy="80" r="2.5" fill="currentColor" /><text x="20" y="182" fill="currentColor">start</text><text x="348" y="102" fill="currentColor">end</text><polyline points="188.4 122.9 185.4 111.3 197.1 108.4" stroke="grey" fill="none" /><line x1="175" y1="20" x2="200" y2="120" stroke="red" stroke-width="1.5" /><text x="199.5" y="74" fill="red">distance</text><circle cx="200" cy="120" r="2.5" fill="currentColor" /><text x="185" y="144" fill="currentColor">project(pt)</text><circle cx="175" cy="20" r="2.5" fill="currentColor" /><text x="184" y="24" fill="currentColor">pt</text></svg>
	#[inline]
	pub fn distance(self, pt: Point2<T>) -> T {
		self.project(pt).distance(pt)
	}

	/// Returns the oriented [`Plane2`](struct@Plane2) through `start` and `end`.
	///
	/// With +X right and +Y up, from `start` toward `end`. The outside is on the **left**, the inside is on the **right**.
	///
	/// <!--LINE2_PLANE--><svg width="440" height="290" viewBox="0 0 440 290" preserveAspectRatio="xMidYMid meet" font-family="monospace" xmlns="http://www.w3.org/2000/svg"><rect x="36" y="140" width="360" height="120" fill="currentColor" fill-opacity="0.08" /><path fill="none" d="M36 260 L406 260 M398 264 L406 260 L398 256" stroke="grey" /><path fill="none" d="M36 260 L36 20 M40 28 L36 20 L32 28" stroke="grey" /><text x="414" y="265" fill="currentColor">x</text><text x="46" y="28" fill="currentColor">y</text><text x="20" y="278" fill="currentColor" font-size="12">0</text><line x1="76" y1="260" x2="76" y2="264" stroke="grey" /><text x="72" y="278" fill="currentColor" font-size="12">1</text><line x1="116" y1="260" x2="116" y2="264" stroke="grey" /><text x="112" y="278" fill="currentColor" font-size="12">2</text><line x1="156" y1="260" x2="156" y2="264" stroke="grey" /><text x="152" y="278" fill="currentColor" font-size="12">3</text><line x1="196" y1="260" x2="196" y2="264" stroke="grey" /><text x="192" y="278" fill="currentColor" font-size="12">4</text><line x1="236" y1="260" x2="236" y2="264" stroke="grey" /><text x="232" y="278" fill="currentColor" font-size="12">5</text><line x1="276" y1="260" x2="276" y2="264" stroke="grey" /><text x="272" y="278" fill="currentColor" font-size="12">6</text><line x1="316" y1="260" x2="316" y2="264" stroke="grey" /><text x="312" y="278" fill="currentColor" font-size="12">7</text><line x1="356" y1="260" x2="356" y2="264" stroke="grey" /><text x="352" y="278" fill="currentColor" font-size="12">8</text><line x1="36" y1="220" x2="32" y2="220" stroke="grey" /><text x="20" y="224" fill="currentColor" font-size="12">1</text><line x1="36" y1="180" x2="32" y2="180" stroke="grey" /><text x="20" y="184" fill="currentColor" font-size="12">2</text><line x1="36" y1="140" x2="32" y2="140" stroke="grey" /><text x="20" y="144" fill="currentColor" font-size="12">3</text><line x1="36" y1="100" x2="32" y2="100" stroke="grey" /><text x="20" y="104" fill="currentColor" font-size="12">4</text><line x1="36" y1="60" x2="32" y2="60" stroke="grey" /><text x="20" y="64" fill="currentColor" font-size="12">5</text><line x1="36" y1="140" x2="396" y2="140" stroke="grey" stroke-dasharray="5.0, 5.0" /><path fill="none" d="M76 140 L316 140 M308 144 L316 140 L308 136" stroke="currentColor" stroke-width="1.5" /><circle cx="76" cy="140" r="2.5" fill="currentColor" /><circle cx="316" cy="140" r="2.5" fill="currentColor" /><path fill="none" d="M196 140 L196 100 M200 108 L196 100 L192 108" stroke="red" stroke-width="1.5" /><text x="167" y="90" fill="red">normal</text><text x="56" y="162" fill="currentColor" font-size="14">start (1,3)</text><text x="286" y="162" fill="currentColor" font-size="14">end (7,3)</text><text x="52" y="225" fill="currentColor" font-size="14">inside (right)</text><circle cx="276" cy="220" r="3" fill="currentColor" /><text x="285" y="225" fill="currentColor" font-size="14">(6,1)</text><text x="52" y="65" fill="currentColor" font-size="14">outside (left)</text><circle cx="276" cy="60" r="3" fill="currentColor" /><text x="285" y="65" fill="currentColor" font-size="14">(6,5)</text></svg>
	///
	/// For a direction `(dx, dy)`, the normal is `(-dy, dx)` normalized.
	///
	/// ```
	/// use cvmath::{Line2, Point2, Trace2, Vec2};
	///
	/// let point = |x, y| Point2(x, y).cast::<f32>();
	/// let line = Line2(point(1, 3), point(7, 3));
	/// let plane = line.plane();
	/// assert_eq!(plane.normal, Vec2::Y);
	/// assert!(plane.inside(point(6, 1)));
	/// assert!(plane.inside(line.start));
	/// assert!(!plane.inside(point(6, 5)));
	/// assert_eq!(Line2(line.end, line.start).plane(), -plane);
	/// ```
	#[inline]
	pub fn plane(self) -> Plane2<T> {
		Plane2::line(self.start, self.end)
	}

	/// Returns the intersection of two nonparallel segments, including their endpoints.
	///
	/// Returns `None` for disjoint, parallel, or zero-length segments.
	/// This includes collinear segments that share just one endpoint.
	///
	/// <!--LINE2_INTERSECT--><svg width="440" height="240" viewBox="0 0 440 240" preserveAspectRatio="xMidYMid meet" font-family="monospace" xmlns="http://www.w3.org/2000/svg"><polyline points="116.0 50.0 116.0 210.0" fill="none" stroke="currentColor" stroke-opacity="0.28" stroke-dasharray="4.0, 4.0" /><polyline points="36.0 50.0 276.0 50.0 276.0 210.0" fill="none" stroke="currentColor" stroke-opacity="0.28" stroke-dasharray="4.0, 4.0" /><polyline points="36.0 170.0 356.0 170.0 356.0 210.0" fill="none" stroke="currentColor" stroke-opacity="0.28" stroke-dasharray="4.0, 4.0" /><polyline points="36.0 90.0 196.0 90.0 196.0 210.0" fill="none" stroke="red" stroke-opacity="0.28" stroke-dasharray="4.0, 4.0" /><path fill="none" d="M36 210 L406 210 M398 214 L406 210 L398 206" stroke="grey" /><path fill="none" d="M36 210 L36 10 M40 18 L36 10 L32 18" stroke="grey" /><text x="414" y="215" fill="currentColor">x</text><text x="46" y="18" fill="currentColor">y</text><text x="20" y="228" fill="currentColor" font-size="12">0</text><line x1="76" y1="210" x2="76" y2="214" stroke="grey" /><text x="72" y="228" fill="currentColor" font-size="12">1</text><line x1="116" y1="210" x2="116" y2="214" stroke="grey" /><text x="112" y="228" fill="currentColor" font-size="12">2</text><line x1="156" y1="210" x2="156" y2="214" stroke="grey" /><text x="152" y="228" fill="currentColor" font-size="12">3</text><line x1="196" y1="210" x2="196" y2="214" stroke="grey" /><text x="192" y="228" fill="currentColor" font-size="12">4</text><line x1="236" y1="210" x2="236" y2="214" stroke="grey" /><text x="232" y="228" fill="currentColor" font-size="12">5</text><line x1="276" y1="210" x2="276" y2="214" stroke="grey" /><text x="272" y="228" fill="currentColor" font-size="12">6</text><line x1="316" y1="210" x2="316" y2="214" stroke="grey" /><text x="312" y="228" fill="currentColor" font-size="12">7</text><line x1="356" y1="210" x2="356" y2="214" stroke="grey" /><text x="352" y="228" fill="currentColor" font-size="12">8</text><line x1="36" y1="170" x2="32" y2="170" stroke="grey" /><text x="20" y="174" fill="currentColor" font-size="12">1</text><line x1="36" y1="130" x2="32" y2="130" stroke="grey" /><text x="20" y="134" fill="currentColor" font-size="12">2</text><line x1="36" y1="90" x2="32" y2="90" stroke="grey" /><text x="20" y="94" fill="currentColor" font-size="12">3</text><line x1="36" y1="50" x2="32" y2="50" stroke="grey" /><text x="20" y="54" fill="currentColor" font-size="12">4</text><line x1="36" y1="170" x2="276" y2="50" stroke="currentColor" stroke-width="1.5" /><circle cx="36" cy="170" r="2.5" fill="currentColor" /><circle cx="276" cy="50" r="2.5" fill="currentColor" /><line x1="116" y1="50" x2="356" y2="170" stroke="currentColor" stroke-width="1.5" /><circle cx="116" cy="50" r="2.5" fill="currentColor" /><circle cx="356" cy="170" r="2.5" fill="currentColor" /><circle cx="196" cy="90" r="4" fill="red" /><text x="175" y="69" fill="red" font-size="14">(4,3)</text><text x="52" y="122" fill="currentColor">line1</text><text x="292" y="122" fill="currentColor">line2</text></svg>
	///
	/// ```
	/// use cvmath::{Line2, Point2};
	///
	/// let line1 = Line2(Point2(0.0, 1.0), Point2(6.0, 4.0));
	/// let line2 = Line2(Point2(2.0, 4.0), Point2(8.0, 1.0));
	/// assert_eq!(line1.intersect(line2), Some(Point2(4.0, 3.0)));
	/// ```
	#[inline]
	pub fn intersect(self, rhs: Line2<T>) -> Option<Point2<T>> {
		let lhs_dir = self.delta();
		let rhs_dir = rhs.delta();
		let denom = lhs_dir.cross(rhs_dir);
		if denom == T::ZERO {
			return None;
		}

		let offset = rhs.start - self.start;
		let t = offset.cross(rhs_dir) / denom;
		let u = offset.cross(lhs_dir) / denom;
		if !(t >= T::ZERO && t <= T::ONE && u >= T::ZERO && u <= T::ONE) {
			return None;
		}

		Some(self.start + lhs_dir * t)
	}
}

impl<T: Scalar> Lerp for Line2<T> {
	type T = T;

	#[inline]
	fn lerp(self, target: Line2<T>, t: T) -> Line2<T> {
		Line2 {
			start: lerp(self.start, target.start, t),
			end: lerp(self.end, target.end, t),
		}
	}
}

//----------------------------------------------------------------

#[cfg(feature = "urandom")]
impl<T> urandom::Distribution<Line2<T>> for urandom::distr::StandardUniform where
	urandom::distr::StandardUniform: urandom::Distribution<Point2<T>>,
{
	#[inline]
	fn sample<R: urandom::Rng + ?Sized>(&self, rand: &mut urandom::Random<R>) -> Line2<T> {
		let distr = urandom::distr::StandardUniform;
		let start = distr.sample(rand);
		let end = distr.sample(rand);
		Line2 { start, end }
	}
}

#[cfg(feature = "urandom")]
impl<T: urandom::distr::SampleUniform> urandom::distr::SampleUniform for Line2<T> {
	type Sampler = Line2<urandom::distr::Uniform<T>>;
}
#[cfg(feature = "urandom")]
impl<T: urandom::distr::SampleUniform> urandom::distr::UniformSampler<Line2<T>> for Line2<urandom::distr::Uniform<T>> where Point2<T>: urandom::distr::SampleUniform {
	#[inline]
	fn try_new(low: Line2<T>, high: Line2<T>) -> Result<Self, urandom::distr::UniformError> {
		let start = Point2::try_new(low.start, high.start)?;
		let end = Point2::try_new(low.end, high.end)?;
		Ok(Line2 { start, end })
	}
	#[inline]
	fn try_new_inclusive(low: Line2<T>, high: Line2<T>) -> Result<Self, urandom::distr::UniformError> where Self: Sized {
		let start = Point2::try_new_inclusive(low.start, high.start)?;
		let end = Point2::try_new_inclusive(low.end, high.end)?;
		Ok(Line2 { start, end })
	}
}
#[cfg(feature = "urandom")]
impl<T: urandom::distr::SampleUniform> urandom::Distribution<Line2<T>> for Line2<urandom::distr::Uniform<T>> {
	#[inline]
	fn sample<R: urandom::Rng + ?Sized>(&self, rand: &mut urandom::Random<R>) -> Line2<T> {
		let start = self.start.sample(rand);
		let end = self.end.sample(rand);
		Line2 { start, end }
	}
}

//----------------------------------------------------------------

impl<T: Float> Trace2<T> for Line2<T> {
	// Line has no inherent orientation
	#[inline]
	fn inside(&self, _pt: Point2<T>) -> bool {
		false
	}

	fn trace(&self, ray: &Ray2<T>) -> Option<Hit2<T>> {
		let delta = self.end - self.start;
		let denom = ray.direction.cross(delta);

		// Parallel => no intersection
		if denom == T::ZERO {
			return None;
		}

		let qp = self.start - ray.origin;
		let distance = qp.cross(delta) / denom;
		let u = qp.cross(ray.direction) / denom;

		if !(distance > ray.distance.min && distance <= ray.distance.max && u >= T::ZERO && u <= T::ONE) {
			return None;
		}

		let point = ray.at(distance);
		// Normal always points toward the ray direction
		let normal = if denom < T::ZERO { delta.ccw() } else { delta.cw() }.norm();
		// Ray always enters the line
		let side = HitSide::Entry;

		Some(Hit2 { point, distance, normal, index: 0, side })
	}
}
