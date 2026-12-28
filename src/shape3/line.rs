use super::*;

/// Line3 shape.
///
/// A closed line segment from `start` to `end`, including both endpoints.
#[derive(Copy, Clone, Debug, Default, Eq, PartialEq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[repr(C)]
pub struct Line3<T> {
	pub start: Point3<T>,
	pub end: Point3<T>,
}

/// Line3 constructor.
#[allow(non_snake_case)]
#[inline]
pub const fn Line3<T>(start: Point3<T>, end: Point3<T>) -> Line3<T> {
	Line3 { start, end }
}

specialized_type!(Line3, Line3f, f32, start: Point3f, end: Point3f);
specialized_type!(Line3, Line3d, f64, start: Point3d, end: Point3d);
specialized_type!(Line3, Line3i, i32, start: Point3i, end: Point3i);

#[cfg(feature = "dataview")]
unsafe impl<T: dataview::Pod> dataview::Pod for Line3<T> {}

impl<T> Line3<T> {
	/// Constructs a closed line segment.
	#[inline]
	pub const fn new(start: Point3<T>, end: Point3<T>) -> Line3<T> {
		Line3 { start, end }
	}

	/// Returns the segments from `start` to `pt` and from `pt` to `end`.
	#[inline]
	pub const fn pinch(self, pt: Point3<T>) -> (Line3<T>, Line3<T>) where T: Copy {
		let Line3 { start, end } = self;
		(Line3(start, pt), Line3(pt, end))
	}

	/// Returns the displacement vector `end - start`.
	#[inline]
	pub fn delta(self) -> Vec3<T> where T: ops::Sub<Output = T> {
		self.end - self.start
	}
}

impl<T: Scalar> Line3<T> {
	/// Returns the smallest axis-aligned box containing the segment.
	#[inline]
	pub fn bounds(&self) -> Bounds3<T> {
		let (mins, maxs) = self.start.min_max(self.end);
		Bounds3 { mins, maxs }
	}
}

impl<T: Float> Line3<T> {
	/// Returns the closest point on the segment to `pt`, including either endpoint.
	///
	/// ```
	/// use cvmath::{Line3, Point3};
	///
	/// let line = Line3(Point3(0.0, 0.0, 0.0), Point3(2.0, 0.0, 0.0));
	/// assert_eq!(line.project(Point3(-1.0, 0.0, 0.0)), line.start);
	/// assert_eq!(line.project(Point3(5.0, 4.0, 0.0)), line.end);
	/// assert_eq!(line.distance(Point3(5.0, 4.0, 0.0)), 5.0);
	/// ```
	#[inline]
	pub fn project(self, pt: Point3<T>) -> Point3<T> {
		self.start + (pt - self.start).project_sat(self.delta())
	}

	/// Returns the distance from `pt` to the closest point on the segment.
	#[inline]
	pub fn distance(self, pt: Point3<T>) -> T {
		self.project(pt).distance(pt)
	}
}

impl<T: Scalar> Lerp for Line3<T> {
	type T = T;

	#[inline]
	fn lerp(self, target: Line3<T>, t: T) -> Line3<T> {
		Line3 {
			start: lerp(self.start, target.start, t),
			end: lerp(self.end, target.end, t),
		}
	}
}

//----------------------------------------------------------------

#[cfg(feature = "urandom")]
impl<T> urandom::Distribution<Line3<T>> for urandom::distr::StandardUniform where
	urandom::distr::StandardUniform: urandom::Distribution<Point3<T>>,
{
	#[inline]
	fn sample<R: urandom::Rng + ?Sized>(&self, rand: &mut urandom::Random<R>) -> Line3<T> {
		let distr = urandom::distr::StandardUniform;
		let start = distr.sample(rand);
		let end = distr.sample(rand);
		Line3 { start, end }
	}
}

#[cfg(feature = "urandom")]
impl<T: urandom::distr::SampleUniform> urandom::distr::SampleUniform for Line3<T> {
	type Sampler = Line3<urandom::distr::Uniform<T>>;
}
#[cfg(feature = "urandom")]
impl<T: urandom::distr::SampleUniform> urandom::distr::UniformSampler<Line3<T>> for Line3<urandom::distr::Uniform<T>> where Point3<T>: urandom::distr::SampleUniform {
	#[inline]
	fn try_new(low: Line3<T>, high: Line3<T>) -> Result<Self, urandom::distr::UniformError> {
		let start = Point3::try_new(low.start, high.start)?;
		let end = Point3::try_new(low.end, high.end)?;
		Ok(Line3 { start, end })
	}
	#[inline]
	fn try_new_inclusive(low: Line3<T>, high: Line3<T>) -> Result<Self, urandom::distr::UniformError> where Self: Sized {
		let start = Point3::try_new_inclusive(low.start, high.start)?;
		let end = Point3::try_new_inclusive(low.end, high.end)?;
		Ok(Line3 { start, end })
	}
}
#[cfg(feature = "urandom")]
impl<T: urandom::distr::SampleUniform> urandom::Distribution<Line3<T>> for Line3<urandom::distr::Uniform<T>> {
	#[inline]
	fn sample<R: urandom::Rng + ?Sized>(&self, rand: &mut urandom::Random<R>) -> Line3<T> {
		let start = self.start.sample(rand);
		let end = self.end.sample(rand);
		Line3 { start, end }
	}
}

//----------------------------------------------------------------

// Lines are not solid
impl<T: Float> Trace3<T> for Line3<T> {
	#[inline]
	fn inside(&self, _pt: Point3<T>) -> bool {
		false
	}

	#[inline]
	fn trace(&self, _ray: &Ray3<T>) -> Option<Hit3<T>> {
		None
	}
}
