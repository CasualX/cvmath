use super::*;

/// Bounds2 shape.
#[derive(Copy, Clone, Debug, Default, Eq, PartialEq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[repr(C)]
pub struct Bounds2<T> {
	pub mins: Point2<T>,
	pub maxs: Point2<T>,
}

/// Bounds2 constructor.
#[allow(non_snake_case)]
#[inline]
pub const fn Bounds2<T>(mins: Point2<T>, maxs: Point2<T>) -> Bounds2<T> {
	Bounds2 { mins, maxs }
}

/// Bounds2 constructor.
///
/// ```
/// use cvmath::{Bounds2, Point2};
///
/// let explicit = cvmath::Bounds2!(1, 2, 3, 4);
/// let splat = cvmath::Bounds2!(5, 6);
/// let zero: Bounds2<i32> = cvmath::Bounds2!();
///
/// assert_eq!(explicit, Bounds2(Point2(1, 2), Point2(3, 4)));
/// assert_eq!(splat, Bounds2(Point2(5, 5), Point2(6, 6)));
/// assert_eq!(zero, Bounds2::ZERO);
/// ```
#[macro_export]
macro_rules! Bounds2 {
	($x_min:expr, $y_min:expr, $x_max:expr, $y_max:expr $(,)?) => {
		$crate::Bounds2 {
			mins: $crate::Point2 { x: $x_min, y: $y_min },
			maxs: $crate::Point2 { x: $x_max, y: $y_max },
		}
	};
	($mins:expr, $maxs:expr $(,)?) => {
		$crate::Bounds2 {
			mins: $crate::Point2 { x: $mins, y: $mins },
			maxs: $crate::Point2 { x: $maxs, y: $maxs },
		}
	};
	() => {
		$crate::Bounds2::ZERO
	};
}

specialized_type!(Bounds2, Bounds2f, f32, mins: Point2f, maxs: Point2f);
specialized_type!(Bounds2, Bounds2d, f64, mins: Point2d, maxs: Point2d);
specialized_type!(Bounds2, Bounds2i, i32, mins: Point2i, maxs: Point2i);

#[cfg(feature = "dataview")]
unsafe impl<T: dataview::Pod> dataview::Pod for Bounds2<T> {}

impl<T: Zero> Bounds2<T> {
	/// Zero bounds.
	pub const ZERO: Bounds2<T> = Bounds2 { mins: Point2::ZERO, maxs: Point2::ZERO };
}
impl<T: Zero + One> Bounds2<T> {
	/// Unit bounds.
	pub const UNIT: Bounds2<T> = Bounds2 { mins: Point2::ZERO, maxs: Point2::ONE };
}

impl<T> Bounds2<T> {
	/// Constructs a new bounds.
	#[inline]
	pub const fn new(mins: Point2<T>, maxs: Point2<T>) -> Bounds2<T> {
		Bounds2 { mins, maxs }
	}
	/// Bounds from the origin to the vector.
	#[inline]
	pub fn vec(maxs: Vec2<T>) -> Bounds2<T> where T: Default {
		let mins = Point2::default();
		Bounds2 { mins, maxs }
	}
	/// Creates a bounds at the given point with size.
	///
	/// ```
	/// use cvmath::{Bounds2, Point2, Vec2};
	///
	/// let p = Point2(3, -4);
	/// let size = Vec2(1, 1);
	/// let bounds = Bounds2::point(p, size);
	/// assert_eq!(bounds.mins, p - size);
	/// assert_eq!(bounds.maxs, p + size);
	/// ```
	#[inline]
	pub fn point(point: Point2<T>, size: Vec2<T>) -> Bounds2<T> where T: Copy + ops::Add<Output = T> + ops::Sub<Output = T> {
		Bounds2 { mins: point - size, maxs: point + size }
	}
	/// Creates a bounds from its minimum point and dimensions.
	///
	/// ```
	/// use cvmath::{Bounds2, Point2};
	///
	/// let bounds = Bounds2::rect(Point2(3, -4), 5, 6);
	/// assert_eq!(bounds.mins, Point2(3, -4));
	/// assert_eq!(bounds.maxs, Point2(8, 2));
	/// ```
	#[inline]
	pub fn rect(point: Point2<T>, width: T, height: T) -> Bounds2<T> where T: Copy + ops::Add<Output = T> {
		Bounds2 { mins: point, maxs: point + Vec2(width, height) }
	}
	/// Casts the bounds to a different unit type.
	#[inline]
	pub fn cast<U>(self) -> Bounds2<U> where T: CastTo<U> {
		Bounds2 {
			mins: self.mins.cast(),
			maxs: self.maxs.cast(),
		}
	}
	/// Normalizes the min and max values ensuring that `self.mins <= self.maxs`.
	///
	/// Because the constructors don't implicitly do this for you,
	/// it is typical to have this call follow the construction of the bounds.
	///
	/// ```
	/// use cvmath::{Bounds2, Point2};
	///
	/// let bounds = Bounds2(Point2(1, 0), Point2(-2, 3)).norm();
	/// assert_eq!(Bounds2(Point2(-2, 0), Point2(1, 3)), bounds);
	/// ```
	#[inline]
	pub fn norm(self) -> Bounds2<T> where T: Extrema {
		let (mins, maxs) = self.mins.min_max(self.maxs);
		Bounds2 { mins, maxs }
	}
	/// Returns the size of the bounds.
	///
	/// ```
	/// use cvmath::{Bounds2, Point2, Vec2};
	///
	/// let bounds = Bounds2(Point2(1, 2), Point2(3, 1));
	/// assert_eq!(Vec2(2, -1), bounds.size());
	/// ```
	#[inline]
	pub fn size(self) -> Vec2<T> where T: ops::Sub<Output = T> {
		self.maxs - self.mins
	}
	/// Returns the bounds inflated by the given amount in all directions.
	///
	/// ```
	/// use cvmath::{Bounds2, Point2, Vec2};
	///
	/// let bounds = Bounds2(Point2(1, 2), Point2(3, 1));
	/// let inflated = bounds.inflate(Vec2(1, 2));
	/// assert_eq!(Bounds2(Point2(0, 0), Point2(4, 3)), inflated);
	/// ```
	#[inline]
	pub fn inflate(self, amount: Vec2<T>) -> Bounds2<T> where T: Copy + ops::Sub<Output = T> + ops::Add<Output = T> {
		Bounds2 {
			mins: self.mins - amount,
			maxs: self.maxs + amount,
		}
	}
	/// Returns the bounds inset by the given amount in all directions.
	///
	/// ```
	/// use cvmath::{Bounds2, Point2};
	///
	/// let bounds = Bounds2(Point2(1, 2), Point2(5, 8));
	/// let inset = bounds.inset(1);
	/// assert_eq!(Bounds2(Point2(2, 3), Point2(4, 7)), inset);
	/// ```
	#[inline]
	pub fn inset(self, amount: T) -> Bounds2<T> where T: Copy + ops::Sub<Output = T> + ops::Add<Output = T> {
		Bounds2 {
			mins: Point2(self.mins.x + amount, self.mins.y + amount),
			maxs: Point2(self.maxs.x - amount, self.maxs.y - amount),
		}
	}
}

impl<T> Bounds2<T> {
	/// Returns whether the point `rhs` is contained within `self`.
	///
	/// <!--CONTAINS-->
	///
	/// ```
	/// use cvmath::{Bounds2, Point2};
	///
	/// let bounds = Bounds2(Point2(1, 1), Point2(4, 3));
	/// assert!(bounds.contains(Point2(1, 1)));
	/// assert!(bounds.contains(Point2(3, 2)));
	///
	/// assert!(!bounds.contains(Point2(0, 0)));
	/// ```
	#[inline]
	pub fn contains(&self, rhs: Point2<T>) -> bool where T: PartialOrd {
		rhs.spatial_ge(&self.mins) && rhs.spatial_le(&self.maxs)
	}
	/// Returns whether the bounds `rhs` is fully contained within `self`.
	///
	/// <!--ENCLOSES-->
	///
	/// ```
	/// use cvmath::{Bounds2, Point2};
	///
	/// let bounds = Bounds2(Point2(1, 1), Point2(4, 3));
	/// let small = Bounds2(Point2(2, 2), Point2(3, 3));
	/// assert!(bounds.encloses(small));
	/// assert!(!small.encloses(bounds));
	///
	/// let overlap = Bounds2(Point2(2, 0), Point2(3, 2));
	/// assert!(!bounds.encloses(overlap));
	/// assert!(!overlap.encloses(bounds));
	/// ```
	#[inline]
	pub fn encloses(&self, rhs: Bounds2<T>) -> bool where T: PartialOrd + fmt::Debug {
		rhs.mins.spatial_ge(&self.mins) && rhs.maxs.spatial_le(&self.maxs)
	}
	/// Returns whether `rhs` is overlapped with `self`.
	///
	/// <!--OVERLAPS-->
	///
	/// ```
	/// use cvmath::{Bounds2, Point2};
	///
	/// let bounds = Bounds2(Point2(1, 1), Point2(4, 3));
	/// let overlap = Bounds2(Point2(2, 0), Point2(3, 2));
	/// assert!(bounds.overlaps(overlap));
	/// assert!(overlap.overlaps(bounds));
	/// ```
	#[inline]
	pub fn overlaps(&self, rhs: Bounds2<T>) -> bool where T: PartialOrd {
		rhs.maxs.spatial_ge(&self.mins) && rhs.mins.spatial_le(&self.maxs)
	}
	/// Includes the point in the bounds.
	pub fn include(self, pt: Point2<T>) -> Bounds2<T> where T: Copy + Extrema {
		let mins = self.mins.min(pt);
		let maxs = self.maxs.max(pt);
		Bounds2 { mins, maxs }
	}
	/// Returns the new bounds containing both `rhs` and `self`.
	///
	/// <!--UNION-->
	///
	/// ```
	/// use cvmath::{Bounds2, Point2};
	///
	/// let bounds = Bounds2(Point2(1, 1), Point2(4, 3));
	/// let other = Bounds2(Point2(2, 0), Point2(3, 2));
	/// let result = Bounds2(Point2(1, 0), Point2(4, 3));
	///
	/// assert_eq!(result, bounds.union(other));
	/// assert_eq!(result, other.union(bounds));
	/// ```
	#[inline]
	pub fn union(self, rhs: Bounds2<T>) -> Bounds2<T> where T: Extrema {
		let mins = self.mins.min(rhs.mins);
		let maxs = self.maxs.max(rhs.maxs);
		Bounds2 { mins, maxs }
	}
	/// Returns the overlapping area (if any) between `rhs` and `self`.
	///
	/// <!--INTERSECT-->
	///
	/// ```
	/// use cvmath::{Bounds2, Point2};
	///
	/// let bounds = Bounds2(Point2(1, 1), Point2(4, 3));
	/// let other = Bounds2(Point2(2, 0), Point2(3, 2));
	/// let result = Bounds2(Point2(2, 1), Point2(3, 2));
	///
	/// assert_eq!(Some(result), bounds.intersect(other));
	/// assert_eq!(Some(result), other.intersect(bounds));
	///
	/// let touching = Bounds2(Point2(0, 1), Point2(1, 3));
	/// let result = Bounds2(Point2(1, 1), Point2(1, 3));
	///
	/// assert_eq!(Some(result), bounds.intersect(touching));
	/// assert_eq!(Some(result), touching.intersect(bounds));
	///
	/// let negative = Bounds2(Point2(-1, -1), Point2(0, 0));
	/// assert_eq!(None, bounds.intersect(negative));
	/// assert_eq!(None, negative.intersect(bounds));
	/// ```
	#[inline]
	pub fn intersect(self, rhs: Bounds2<T>) -> Option<Bounds2<T>> where T: PartialOrd + Extrema {
		let mins = self.mins.max(rhs.mins);
		let maxs = self.maxs.min(rhs.maxs);
		if mins.spatial_le(&maxs) {
			Some(Bounds2 { mins, maxs })
		}
		else {
			None
		}
	}
}

impl<T: Float> Bounds2<T> {
	/// Empty bounds represented by inverted infinities.
	///
	/// Useful as the initial accumulator for [include](Bounds2::include) or [union](Bounds2::union).
	pub const EMPTY: Bounds2<T> = Bounds2 {
		mins: Point2 { x: T::INFINITY, y: T::INFINITY },
		maxs: Point2 { x: T::NEG_INFINITY, y: T::NEG_INFINITY },
	};

	/// Constructs bounds that enclose all bounds in the given iterator.
	///
	/// Returns [`EMPTY`](Bounds2::EMPTY) if the iterator is empty.
	#[inline]
	pub fn collection<I: IntoIterator<Item = Bounds2<T>>>(bounds: I) -> Bounds2<T> {
		<Bounds2<T> as FromIterator<Bounds2<T>>>::from_iter(bounds)
	}
}

impl<T: Float> FromIterator<Bounds2<T>> for Bounds2<T> {
	#[inline]
	fn from_iter<I: IntoIterator<Item = Bounds2<T>>>(iter: I) -> Self {
		iter.into_iter().fold(Self::EMPTY, Bounds2::union)
	}
}
impl<T: Float> FromIterator<Point2<T>> for Bounds2<T> {
	#[inline]
	fn from_iter<I: IntoIterator<Item = Point2<T>>>(iter: I) -> Self {
		iter.into_iter().fold(Self::EMPTY, Bounds2::include)
	}
}

impl<T> Bounds2<T> {
	/// Returns whether `rhs` is strictly contained within `self`.
	///
	/// <!--STRICTLY_CONTAINS-->
	#[inline]
	pub fn strictly_contains(&self, rhs: Point2<T>) -> bool where T: PartialOrd {
		rhs.spatial_gt(&self.mins) && rhs.spatial_lt(&self.maxs)
	}
	/// Returns whether `rhs` is strictly contained within `self`.
	///
	/// <!--STRICTLY_ENCLOSES-->
	#[inline]
	pub fn strictly_encloses(&self, rhs: Bounds2<T>) -> bool where T: PartialOrd {
		rhs.mins.spatial_gt(&self.mins) && rhs.maxs.spatial_lt(&self.maxs)
	}
	/// Returns whether `rhs` is strictly overlapped with `self`.
	///
	/// <!--STRICTLY_OVERLAPS-->
	#[inline]
	pub fn strictly_overlaps(&self, rhs: Bounds2<T>) -> bool where T: PartialOrd {
		rhs.maxs.spatial_gt(&self.mins) && rhs.mins.spatial_lt(&self.maxs)
	}
	/// Returns the overlapping area (not empty) between `rhs` and `self`.
	///
	/// <!--STRICTLY_INTERSECT-->
	#[inline]
	pub fn strictly_intersect(self, rhs: Bounds2<T>) -> Option<Bounds2<T>> where T: PartialOrd + Extrema {
		let mins = self.mins.max(rhs.mins);
		let maxs = self.maxs.min(rhs.maxs);
		if mins.spatial_lt(&maxs) {
			Some(Bounds2 { mins, maxs })
		}
		else {
			None
		}
	}
}

impl<T: Copy + ops::Add<T, Output = T>> ops::Add<Vec2<T>> for Bounds2<T> {
	type Output = Bounds2<T>;
	#[inline]
	fn add(self, rhs: Vec2<T>) -> Bounds2<T> {
		Bounds2 {
			mins: self.mins + rhs,
			maxs: self.maxs + rhs,
		}
	}
}
impl<T: Copy + ops::Sub<T, Output = T>> ops::Sub<Vec2<T>> for Bounds2<T> {
	type Output = Bounds2<T>;
	#[inline]
	fn sub(self, rhs: Vec2<T>) -> Bounds2<T> {
		Bounds2 {
			mins: self.mins - rhs,
			maxs: self.maxs - rhs,
		}
	}
}
impl<T: Copy + ops::AddAssign<T>> ops::AddAssign<Vec2<T>> for Bounds2<T> {
	#[inline]
	fn add_assign(&mut self, rhs: Vec2<T>) {
		self.mins += rhs;
		self.maxs += rhs;
	}
}
impl<T: Copy + ops::SubAssign<T>> ops::SubAssign<Vec2<T>> for Bounds2<T> {
	#[inline]
	fn sub_assign(&mut self, rhs: Vec2<T>) {
		self.mins -= rhs;
		self.maxs -= rhs;
	}
}

impl<T: Scalar> Lerp for Bounds2<T> {
	type T = T;

	#[inline]
	fn lerp(self, target: Bounds2<T>, t: T) -> Bounds2<T> {
		Bounds2 {
			mins: lerp(self.mins, target.mins, t),
			maxs: lerp(self.maxs, target.maxs, t),
		}
	}
}

impl<T> AsRef<[Point2<T>; 2]> for Bounds2<T> {
	#[inline]
	fn as_ref(&self) -> &[Point2<T>; 2] {
		unsafe { core::mem::transmute(self) }
	}
}
impl<T> AsMut<[Point2<T>; 2]> for Bounds2<T> {
	#[inline]
	fn as_mut(&mut self) -> &mut [Point2<T>; 2] {
		unsafe { core::mem::transmute(self) }
	}
}
impl<T> From<[Point2<T>; 2]> for Bounds2<T> {
	#[inline]
	fn from([mins, maxs]: [Point2<T>; 2]) -> Bounds2<T> {
		Bounds2 { mins, maxs }
	}
}
impl<T> From<Bounds2<T>> for [Point2<T>; 2] {
	#[inline]
	fn from(bounds: Bounds2<T>) -> [Point2<T>; 2] {
		[bounds.mins, bounds.maxs]
	}
}

//----------------------------------------------------------------

impl<T: Scalar> Bounds2<T> {
	/// X coordinate of the left side.
	#[inline]
	pub const fn left(&self) -> T {
		self.mins.x
	}
	/// X coordinate of the right side.
	#[inline]
	pub const fn right(&self) -> T {
		self.maxs.x
	}
	/// Y coordinate of the top side.
	#[inline]
	pub const fn top(&self) -> T {
		self.mins.y
	}
	/// Y coordinate of the bottom side.
	#[inline]
	pub const fn bottom(&self) -> T {
		self.maxs.y
	}
	/// Width of the rectangle.
	#[inline]
	pub fn width(&self) -> T {
		self.maxs.x - self.mins.x
	}
	/// Height of the rectangle.
	#[inline]
	pub fn height(&self) -> T {
		self.maxs.y - self.mins.y
	}
	/// Area of the rectangle.
	#[inline]
	pub fn area(&self) -> T {
		(self.maxs.x - self.mins.x) * (self.maxs.y - self.mins.y)
	}
	/// Center of the rectangle.
	#[inline]
	pub fn center(&self) -> Point2<T> {
		(self.mins + self.maxs) / (T::ONE + T::ONE)
	}
	/// Top left corner of the rectangle.
	#[inline]
	pub const fn top_left(&self) -> Point2<T> {
		self.mins
	}
	/// Top right corner of the rectangle.
	#[inline]
	pub const fn top_right(&self) -> Point2<T> {
		Point2 { x: self.maxs.x, y: self.mins.y }
	}
	/// Bottom left corner of the rectangle.
	#[inline]
	pub const fn bottom_left(&self) -> Point2<T> {
		Point2 { x: self.mins.x, y: self.maxs.y }
	}
	/// Bottom right corner of the rectangle.
	#[inline]
	pub const fn bottom_right(&self) -> Point2<T> {
		self.maxs
	}
	/// Top side of the rectangle.
	#[inline]
	pub const fn top_side(&self) -> Line2<T> {
		Line2 {
			start: self.top_left(),
			end: self.top_right(),
		}
	}
	/// Right side of the rectangle.
	#[inline]
	pub const fn right_side(&self) -> Line2<T> {
		Line2 {
			start: self.top_right(),
			end: self.bottom_right(),
		}
	}
	/// Bottom side of the rectangle.
	#[inline]
	pub const fn bottom_side(&self) -> Line2<T> {
		Line2 {
			start: self.bottom_right(),
			end: self.bottom_left(),
		}
	}
	/// Left side of the rectangle.
	#[inline]
	pub const fn left_side(&self) -> Line2<T> {
		Line2 {
			start: self.bottom_left(),
			end: self.top_left(),
		}
	}
	/// Computes the aspect ratio _(width / height)_.
	#[inline]
	pub fn aspect_ratio(&self) -> T where T: Float {
		self.width() / self.height()
	}
	/// Transform of the unit square.
	#[inline]
	pub fn transform(self) -> Transform2<T> {
		Transform2::compose(
			Vec2(self.width(), T::ZERO),
			Vec2(T::ZERO, self.height()),
			self.mins,
		)
	}
}

impl<T: Scalar> Bounds2<T> {
	/// Returns a new bounds with the left side set to `left`.
	#[inline]
	#[must_use]
	pub const fn set_left(self, left: T) -> Bounds2<T> {
		Bounds2 { mins: Point2 { x: left, ..self.mins }, ..self }
	}
	/// Returns a new bounds with the right side set to `right`.
	#[inline]
	#[must_use]
	pub const fn set_right(self, right: T) -> Bounds2<T> {
		Bounds2 { maxs: Point2 { x: right, ..self.maxs }, ..self }
	}
	/// Returns a new bounds with the top side set to `top`.
	#[inline]
	#[must_use]
	pub const fn set_top(self, top: T) -> Bounds2<T> {
		Bounds2 { mins: Point2 { y: top, ..self.mins }, ..self }
	}
	/// Returns a new bounds with the bottom side set to `bottom`.
	#[inline]
	#[must_use]
	pub const fn set_bottom(self, bottom: T) -> Bounds2<T> {
		Bounds2 { maxs: Point2 { y: bottom, ..self.maxs }, ..self }
	}
	/// Returns a new bounds with the top left corner set to `top_left`.
	#[inline]
	#[must_use]
	pub const fn set_top_left(self, top_left: Point2<T>) -> Bounds2<T> {
		Bounds2 { mins: top_left, ..self }
	}
	/// Returns a new bounds with the top right corner set to `top_right`.
	#[inline]
	#[must_use]
	pub const fn set_top_right(self, top_right: Point2<T>) -> Bounds2<T> {
		Bounds2 { mins: Point2 { y: top_right.y, ..self.mins }, maxs: Point2 { x: top_right.x, ..self.maxs }, ..self }
	}
	/// Returns a new bounds with the bottom left corner set to `bottom_left`.
	#[inline]
	#[must_use]
	pub const fn set_bottom_left(self, bottom_left: Point2<T>) -> Bounds2<T> {
		Bounds2 { mins: Point2 { x: bottom_left.x, ..self.mins }, maxs: Point2 { y: bottom_left.y, ..self.maxs }, ..self }
	}
	/// Returns a new bounds with the bottom right corner set to `bottom_right`.
	#[inline]
	#[must_use]
	pub const fn set_bottom_right(self, bottom_right: Point2<T>) -> Bounds2<T> {
		Bounds2 { maxs: bottom_right, ..self }
	}
}

//----------------------------------------------------------------

#[cfg(feature = "urandom")]
impl<T: Scalar> urandom::Distribution<Bounds2<T>> for urandom::distr::StandardUniform where
	urandom::distr::StandardUniform: urandom::Distribution<Point2<T>>,
{
	#[inline]
	fn sample<R: urandom::Rng + ?Sized>(&self, rand: &mut urandom::Random<R>) -> Bounds2<T> {
		let distr = urandom::distr::StandardUniform;
		let mins = distr.sample(rand);
		let maxs = distr.sample(rand);
		Bounds2 { mins, maxs }.norm()
	}
}

#[cfg(feature = "urandom")]
impl<T: urandom::distr::SampleUniform> urandom::distr::SampleUniform for Bounds2<T> {
	type Sampler = Bounds2<urandom::distr::Uniform<T>>;
}
#[cfg(feature = "urandom")]
impl<T: urandom::distr::SampleUniform> urandom::distr::UniformSampler<Bounds2<T>> for Bounds2<urandom::distr::Uniform<T>> where Point2<T>: urandom::distr::SampleUniform {
	#[inline]
	fn try_new(low: Bounds2<T>, high: Bounds2<T>) -> Result<Self, urandom::distr::UniformError> {
		let mins = Point2::try_new(low.mins, high.mins)?;
		let maxs = Point2::try_new(low.maxs, high.maxs)?;
		Ok(Bounds2 { mins, maxs })
	}
	#[inline]
	fn try_new_inclusive(low: Bounds2<T>, high: Bounds2<T>) -> Result<Self, urandom::distr::UniformError> where Self: Sized {
		let mins = Point2::try_new_inclusive(low.mins, high.mins)?;
		let maxs = Point2::try_new_inclusive(low.maxs, high.maxs)?;
		Ok(Bounds2 { mins, maxs })
	}
}
#[cfg(feature = "urandom")]
impl<T: urandom::distr::SampleUniform> urandom::Distribution<Bounds2<T>> for Bounds2<urandom::distr::Uniform<T>> {
	#[inline]
	fn sample<R: urandom::Rng + ?Sized>(&self, rand: &mut urandom::Random<R>) -> Bounds2<T> {
		let mins = self.mins.sample(rand);
		let maxs = self.maxs.sample(rand);
		Bounds2 { mins, maxs }
	}
}

//----------------------------------------------------------------

impl<T: Float> Trace2<T> for Bounds2<T> {
	#[inline]
	fn inside(&self, pt: Point2<T>) -> bool {
		self.contains(pt)
	}

	fn trace(&self, ray: &Ray2<T>) -> Option<Hit2<T>> {
		let inv_dir = ray.direction.map(|d| T::ONE / d);

		let tmin = (self.mins - ray.origin) * inv_dir;
		let tmax = (self.maxs - ray.origin) * inv_dir;
		let (tmin, tmax) = tmin.min_max(tmax);

		let t0 = tmin.vmax();
		let t1 = tmax.vmin();

		let distance = if !(t0 <= t1) { return None }
		else if t0 > ray.distance.min && t0 <= ray.distance.max { t0 }
		else if t1 > ray.distance.min && t1 <= ray.distance.max { t1 }
		else { return None };

		// Outward shape normal: use direction sign per axis
		let sign = ray.direction.map(T::signum);

		// Calculate the normal based on which axis was hit
		let normal = (
			Vec2::dup(distance).eq(tmin).select(-sign, Vec2::ZERO) +
			Vec2::dup(distance).eq(tmax).select( sign, Vec2::ZERO)
		).norm();

		let point = ray.at(distance);
		let (normal, side) = if normal.dot(ray.direction) < T::ZERO {
			(normal, HitSide::Entry)
		}
		else {
			(-normal, HitSide::Exit)
		};

		Some(Hit2 { point, distance, normal, index: 0, side })
	}
}
