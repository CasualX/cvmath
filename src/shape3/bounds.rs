use super::*;

//----------------------------------------------------------------

/// Bounds3 shape.
#[derive(Copy, Clone, Debug, Default, Eq, PartialEq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[repr(C)]
pub struct Bounds3<T> {
	pub mins: Point3<T>,
	pub maxs: Point3<T>,
}

/// Bounds3 constructor.
#[allow(non_snake_case)]
#[inline]
pub const fn Bounds3<T>(mins: Point3<T>, maxs: Point3<T>) -> Bounds3<T> {
	Bounds3 { mins, maxs }
}

/// Bounds3 constructor.
///
/// ```
/// use cvmath::{Bounds3, Point3};
///
/// let explicit = cvmath::Bounds3!(1, 2, 3, 4, 5, 6);
/// let splat = cvmath::Bounds3!(7, 8);
/// let zero: Bounds3<i32> = cvmath::Bounds3!();
///
/// assert_eq!(explicit, Bounds3(Point3(1, 2, 3), Point3(4, 5, 6)));
/// assert_eq!(splat, Bounds3(Point3(7, 7, 7), Point3(8, 8, 8)));
/// assert_eq!(zero, Bounds3::ZERO);
/// ```
#[macro_export]
macro_rules! Bounds3 {
	($x_min:expr, $y_min:expr, $z_min:expr, $x_max:expr, $y_max:expr, $z_max:expr $(,)?) => {
		$crate::Bounds3 {
			mins: $crate::Point3 { x: $x_min, y: $y_min, z: $z_min },
			maxs: $crate::Point3 { x: $x_max, y: $y_max, z: $z_max },
		}
	};
	($mins:expr, $maxs:expr $(,)?) => {
		$crate::Bounds3 {
			mins: $crate::Point3 { x: $mins, y: $mins, z: $mins },
			maxs: $crate::Point3 { x: $maxs, y: $maxs, z: $maxs },
		}
	};
	() => {
		$crate::Bounds3::ZERO
	};
}

specialized_type!(Bounds3, Bounds3f, f32, mins: Point3f, maxs: Point3f);
specialized_type!(Bounds3, Bounds3d, f64, mins: Point3d, maxs: Point3d);
specialized_type!(Bounds3, Bounds3i, i32, mins: Point3i, maxs: Point3i);

#[cfg(feature = "dataview")]
unsafe impl<T: dataview::Pod> dataview::Pod for Bounds3<T> {}

impl<T: Zero> Bounds3<T> {
	/// Zero bounds.
	pub const ZERO: Bounds3<T> = Bounds3 { mins: Point3::ZERO, maxs: Point3::ZERO };
}
impl<T: Zero + One> Bounds3<T> {
	/// Unit bounds.
	pub const UNIT: Bounds3<T> = Bounds3 { mins: Point3::ZERO, maxs: Point3::ONE };
}

impl<T> Bounds3<T> {
	/// Constructs a new bounds.
	#[inline]
	pub const fn new(mins: Point3<T>, maxs: Point3<T>) -> Bounds3<T> {
		Bounds3 { mins, maxs }
	}
	/// Bounds from the origin to the vector.
	#[inline]
	pub fn vec(maxs: Vec3<T>) -> Bounds3<T> where T: Default {
		let mins = Point3::default();
		Bounds3 { mins, maxs }
	}
	/// Creates a bounds at the given point with size.
	///
	/// ```
	/// use cvmath::{Bounds3, Point3, Vec3};
	///
	/// let p = Point3(3, -4, 5);
	/// let size = Vec3(1, 2, 3);
	/// let bounds = Bounds3::point(p, size);
	/// assert_eq!(bounds.mins, p - size);
	/// assert_eq!(bounds.maxs, p + size);
	/// ```
	#[inline]
	pub fn point(point: Point3<T>, size: Vec3<T>) -> Bounds3<T> where T: Copy + ops::Add<Output = T> + ops::Sub<Output = T> {
		Bounds3 { mins: point - size, maxs: point + size }
	}
	/// Creates a bounds from its minimum point and dimensions.
	///
	/// ```
	/// use cvmath::{Bounds3, Point3};
	///
	/// let bounds = Bounds3::cuboid(Point3(3, -4, 5), 6, 7, 8);
	/// assert_eq!(bounds.mins, Point3(3, -4, 5));
	/// assert_eq!(bounds.maxs, Point3(9, 3, 13));
	/// ```
	#[inline]
	pub fn cuboid(point: Point3<T>, width: T, height: T, depth: T) -> Bounds3<T> where T: Copy + ops::Add<Output = T> {
		Bounds3 { mins: point, maxs: point + Vec3(width, height, depth) }
	}
	/// Normalizes the min and max values ensuring that `self.mins <= self.maxs`.
	///
	/// Because the constructors don't implicitly do this for you,
	/// it is typical to have this call follow the construction of the bounds.
	#[inline]
	pub fn norm(self) -> Bounds3<T> where T: Extrema {
		let (mins, maxs) = self.mins.min_max(self.maxs);
		Bounds3 { mins, maxs }
	}
	/// Returns the size of the bounds.
	///
	/// ```
	/// use cvmath::{Bounds3, Point3, Vec3};
	///
	/// let bounds = Bounds3(Point3(1, 1, 3), Point3(3, 2, 3));
	/// assert_eq!(Vec3(2, 1, 0), bounds.size());
	/// ```
	#[inline]
	pub fn size(self) -> Vec3<T> where T: ops::Sub<Output = T> {
		self.maxs - self.mins
	}
	/// Returns the bounds inflated by the given amount in all directions.
	///
	/// ```
	/// use cvmath::{Bounds3, Point3, Vec3};
	///
	/// let bounds = Bounds3(Point3(1, 2, 3), Point3(4, 5, 6));
	/// let inflated = bounds.inflate(Vec3(1, 2, 3));
	/// assert_eq!(Bounds3(Point3(0, 0, 0), Point3(5, 7, 9)), inflated);
	/// ```
	#[inline]
	pub fn inflate(self, amount: Vec3<T>) -> Bounds3<T> where T: Copy + ops::Sub<Output = T> + ops::Add<Output = T> {
		Bounds3 {
			mins: self.mins - amount,
			maxs: self.maxs + amount,
		}
	}
	/// Returns the bounds inset by the given amount in all directions.
	///
	/// ```
	/// use cvmath::{Bounds3, Point3};
	///
	/// let bounds = Bounds3(Point3(1, 2, 3), Point3(6, 8, 10));
	/// let inset = bounds.inset(1);
	/// assert_eq!(Bounds3(Point3(2, 3, 4), Point3(5, 7, 9)), inset);
	/// ```
	#[inline]
	pub fn inset(self, amount: T) -> Bounds3<T> where T: Copy + ops::Sub<Output = T> + ops::Add<Output = T> {
		Bounds3 {
			mins: Point3(self.mins.x + amount, self.mins.y + amount, self.mins.z + amount),
			maxs: Point3(self.maxs.x - amount, self.maxs.y - amount, self.maxs.z - amount),
		}
	}
}

impl<T> Bounds3<T> {
	/// Returns whether the point `rhs` is contained within `self`.
	#[inline]
	pub fn contains(&self, rhs: Point3<T>) -> bool where T: PartialOrd {
		rhs.spatial_ge(&self.mins) && rhs.spatial_le(&self.maxs)
	}
	/// Returns whether the bounds `rhs` is fully contained within `self`.
	#[inline]
	pub fn encloses(&self, rhs: Bounds3<T>) -> bool where T: PartialOrd {
		rhs.mins.spatial_ge(&self.mins) && rhs.maxs.spatial_le(&self.maxs)
	}
	/// Returns whether `rhs` is overlapped with `self`.
	#[inline]
	pub fn overlaps(&self, rhs: Bounds3<T>) -> bool where T: PartialOrd {
		rhs.maxs.spatial_ge(&self.mins) && rhs.mins.spatial_le(&self.maxs)
	}
	/// Includes the point in the bounds.
	pub fn include(self, pt: Point3<T>) -> Bounds3<T> where T: Copy + Extrema {
		let mins = self.mins.min(pt);
		let maxs = self.maxs.max(pt);
		Bounds3 { mins, maxs }
	}
	/// Returns the new bounds containing both `rhs` and `self`.
	#[inline]
	pub fn union(self, rhs: Bounds3<T>) -> Bounds3<T> where T: Extrema {
		let mins = self.mins.min(rhs.mins);
		let maxs = self.maxs.max(rhs.maxs);
		Bounds3 { mins, maxs }
	}
	/// Returns the overlapping area (if any) between `rhs` and `self`.
	#[inline]
	pub fn intersect(self, rhs: Bounds3<T>) -> Option<Bounds3<T>> where T: PartialOrd + Extrema {
		let mins = self.mins.max(rhs.mins);
		let maxs = self.maxs.min(rhs.maxs);
		if mins.spatial_le(&maxs) {
			Some(Bounds3 { mins, maxs })
		}
		else {
			None
		}
	}
}

impl<T: Float> Bounds3<T> {
	/// Empty bounds represented by inverted infinities.
	///
	/// Useful as the initial accumulator for [include](Bounds3::include) or [union](Bounds3::union).
	pub const EMPTY: Bounds3<T> = Bounds3 {
		mins: Point3 { x: T::INFINITY, y: T::INFINITY, z: T::INFINITY },
		maxs: Point3 { x: T::NEG_INFINITY, y: T::NEG_INFINITY, z: T::NEG_INFINITY },
	};

	/// Constructs bounds that enclose all bounds in the given iterator.
	///
	/// Returns [`EMPTY`](Bounds3::EMPTY) if the iterator is empty.
	#[inline]
	pub fn collection<I: IntoIterator<Item = Bounds3<T>>>(bounds: I) -> Bounds3<T> {
		<Bounds3<T> as FromIterator<Bounds3<T>>>::from_iter(bounds)
	}
}

impl<T: Float> FromIterator<Bounds3<T>> for Bounds3<T> {
	#[inline]
	fn from_iter<I: IntoIterator<Item = Bounds3<T>>>(iter: I) -> Bounds3<T> {
		iter.into_iter().fold(Self::EMPTY, Bounds3::union)
	}
}
impl<T: Float> FromIterator<Point3<T>> for Bounds3<T> {
	#[inline]
	fn from_iter<I: IntoIterator<Item = Point3<T>>>(iter: I) -> Bounds3<T> {
		iter.into_iter().fold(Bounds3::EMPTY, Bounds3::include)
	}
}

impl<T> Bounds3<T> {
	/// Returns whether `rhs` is strictly contained within `self`.
	#[inline]
	pub fn strictly_contains(&self, rhs: Point3<T>) -> bool where T: PartialOrd {
		rhs.spatial_gt(&self.mins) && rhs.spatial_lt(&self.maxs)
	}
	/// Returns whether `rhs` is strictly contained within `self`.
	#[inline]
	pub fn strictly_encloses(&self, rhs: Bounds3<T>) -> bool where T: PartialOrd {
		rhs.mins.spatial_gt(&self.mins) && rhs.maxs.spatial_lt(&self.maxs)
	}
	/// Returns whether `rhs` is strictly overlapped with `self`.
	#[inline]
	pub fn strictly_overlaps(&self, rhs: Bounds3<T>) -> bool where T: PartialOrd {
		rhs.maxs.spatial_gt(&self.mins) && rhs.mins.spatial_lt(&self.maxs)
	}
	/// Returns the overlapping area (not empty) between `rhs` and `self`.
	#[inline]
	pub fn strictly_intersect(self, rhs: Bounds3<T>) -> Option<Bounds3<T>> where T: PartialOrd + Extrema {
		let mins = self.mins.max(rhs.mins);
		let maxs = self.maxs.min(rhs.maxs);
		if mins.spatial_lt(&maxs) {
			Some(Bounds3 { mins, maxs })
		}
		else {
			None
		}
	}
}

impl<T: Copy + ops::Add<T, Output = T>> ops::Add<Vec3<T>> for Bounds3<T> {
	type Output = Bounds3<T>;
	#[inline]
	fn add(self, rhs: Vec3<T>) -> Bounds3<T> {
		Bounds3 {
			mins: self.mins + rhs,
			maxs: self.maxs + rhs,
		}
	}
}
impl<T: Copy + ops::Sub<T, Output = T>> ops::Sub<Vec3<T>> for Bounds3<T> {
	type Output = Bounds3<T>;
	#[inline]
	fn sub(self, rhs: Vec3<T>) -> Bounds3<T> {
		Bounds3 {
			mins: self.mins - rhs,
			maxs: self.maxs - rhs,
		}
	}
}
impl<T: Copy + ops::AddAssign<T>> ops::AddAssign<Vec3<T>> for Bounds3<T> {
	#[inline]
	fn add_assign(&mut self, rhs: Vec3<T>) {
		self.mins += rhs;
		self.maxs += rhs;
	}
}
impl<T: Copy + ops::SubAssign<T>> ops::SubAssign<Vec3<T>> for Bounds3<T> {
	#[inline]
	fn sub_assign(&mut self, rhs: Vec3<T>) {
		self.mins -= rhs;
		self.maxs -= rhs;
	}
}

impl<T: Scalar> Lerp for Bounds3<T> {
	type T = T;

	#[inline]
	fn lerp(self, rhs: Bounds3<T>, t: T) -> Bounds3<T> {
		Bounds3 {
			mins: lerp(self.mins, rhs.mins, t),
			maxs: lerp(self.maxs, rhs.maxs, t),
		}
	}
}

impl<T> AsRef<[Point3<T>; 2]> for Bounds3<T> {
	#[inline]
	fn as_ref(&self) -> &[Point3<T>; 2] {
		unsafe { core::mem::transmute(self) }
	}
}
impl<T> AsMut<[Point3<T>; 2]> for Bounds3<T> {
	#[inline]
	fn as_mut(&mut self) -> &mut [Point3<T>; 2] {
		unsafe { core::mem::transmute(self) }
	}
}
impl<T> From<[Point3<T>; 2]> for Bounds3<T> {
	#[inline]
	fn from([mins, maxs]: [Point3<T>; 2]) -> Bounds3<T> {
		Bounds3 { mins, maxs }
	}
}
impl<T> From<Bounds3<T>> for [Point3<T>; 2] {
	#[inline]
	fn from(bounds: Bounds3<T>) -> [Point3<T>; 2] {
		[bounds.mins, bounds.maxs]
	}
}

//----------------------------------------------------------------

impl<T> Bounds3<T> {
	/// Casts the bounds to a different unit type.
	#[inline]
	pub fn cast<U>(self) -> Bounds3<U> where T: CastTo<U> {
		Bounds3 {
			mins: self.mins.cast(),
			maxs: self.maxs.cast(),
		}
	}
}

impl<T: Scalar> Bounds3<T> {
	/// Width of the Bounds3.
	#[inline]
	pub fn width(&self) -> T {
		self.maxs.x - self.mins.x
	}
	/// Height of the Bounds3.
	#[inline]
	pub fn height(&self) -> T {
		self.maxs.y - self.mins.y
	}
	/// Depth of the Bounds3.
	#[inline]
	pub fn depth(&self) -> T {
		self.maxs.z - self.mins.z
	}
	/// Surface area of the Bounds3.
	#[inline]
	pub fn area(&self) -> T {
		let size = self.size();
		(T::ONE + T::ONE) * (size.x * size.y + size.y * size.z + size.z * size.x)
	}
	/// Volume of the Bounds3.
	#[inline]
	pub fn volume(&self) -> T {
		(self.maxs.x - self.mins.x) * (self.maxs.y - self.mins.y) * (self.maxs.z - self.mins.z)
	}
	/// Center of the Bounds3.
	#[inline]
	pub fn center(&self) -> Point3<T> {
		(self.mins + self.maxs) / (T::ONE + T::ONE)
	}
	/// Transform of the unit cube.
	#[inline]
	pub fn transform(self) -> Transform3<T> {
		Transform3::compose(
			Vec3(self.width(), T::ZERO, T::ZERO),
			Vec3(T::ZERO, self.height(), T::ZERO),
			Vec3(T::ZERO, T::ZERO, self.depth()),
			self.mins,
		)
	}
}

//----------------------------------------------------------------

#[cfg(feature = "urandom")]
impl<T: Scalar> urandom::Distribution<Bounds3<T>> for urandom::distr::StandardUniform where
	urandom::distr::StandardUniform: urandom::Distribution<Point3<T>>,
{
	#[inline]
	fn sample<R: urandom::Rng + ?Sized>(&self, rand: &mut urandom::Random<R>) -> Bounds3<T> {
		let distr = urandom::distr::StandardUniform;
		let mins = distr.sample(rand);
		let maxs = distr.sample(rand);
		Bounds3 { mins, maxs }.norm()
	}
}

#[cfg(feature = "urandom")]
impl<T: urandom::distr::SampleUniform> urandom::distr::SampleUniform for Bounds3<T> {
	type Sampler = Bounds3<urandom::distr::Uniform<T>>;
}
#[cfg(feature = "urandom")]
impl<T: urandom::distr::SampleUniform> urandom::distr::UniformSampler<Bounds3<T>> for Bounds3<urandom::distr::Uniform<T>> where Point3<T>: urandom::distr::SampleUniform {
	#[inline]
	fn try_new(low: Bounds3<T>, high: Bounds3<T>) -> Result<Self, urandom::distr::UniformError> {
		let mins = Point3::try_new(low.mins, high.mins)?;
		let maxs = Point3::try_new(low.maxs, high.maxs)?;
		Ok(Bounds3 { mins, maxs })
	}
	#[inline]
	fn try_new_inclusive(low: Bounds3<T>, high: Bounds3<T>) -> Result<Self, urandom::distr::UniformError> where Self: Sized {
		let mins = Point3::try_new_inclusive(low.mins, high.mins)?;
		let maxs = Point3::try_new_inclusive(low.maxs, high.maxs)?;
		Ok(Bounds3 { mins, maxs })
	}
}
#[cfg(feature = "urandom")]
impl<T: urandom::distr::SampleUniform> urandom::Distribution<Bounds3<T>> for Bounds3<urandom::distr::Uniform<T>> {
	#[inline]
	fn sample<R: urandom::Rng + ?Sized>(&self, rand: &mut urandom::Random<R>) -> Bounds3<T> {
		let mins = self.mins.sample(rand);
		let maxs = self.maxs.sample(rand);
		Bounds3 { mins, maxs }
	}
}

//----------------------------------------------------------------

impl<T: Float> Trace3<T> for Bounds3<T> {
	#[inline]
	fn inside(&self, pt: Point3<T>) -> bool {
		self.contains(pt)
	}

	fn trace(&self, ray: &Ray3<T>) -> Option<Hit3<T>> {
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
			Vec3::dup(distance).eq(tmin).select(-sign, Vec3::ZERO) +
			Vec3::dup(distance).eq(tmax).select( sign, Vec3::ZERO)
		).norm();

		let point = ray.at(distance);

		let (normal, side) = if normal.dot(ray.direction) < T::ZERO {
			(normal, HitSide::Entry)
		}
		else {
			(-normal, HitSide::Exit)
		};

		Some(Hit3 { point, distance, normal, index: 0, side })
	}
}
