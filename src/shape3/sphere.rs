use super::*;

/// Sphere shape.
#[derive(Copy, Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[repr(C)]
pub struct Sphere<T> {
	/// The center of the sphere.
	pub center: Point3<T>,

	/// The radius of the sphere.
	pub radius: T,
}

/// Sphere constructor.
#[allow(non_snake_case)]
#[inline]
pub const fn Sphere<T>(center: Point3<T>, radius: T) -> Sphere<T> {
	Sphere { center, radius }
}

#[cfg(feature = "dataview")]
unsafe impl<T: dataview::Pod> dataview::Pod for Sphere<T> {}

impl<T> Sphere<T> {
	/// Constructs a new sphere.
	#[inline]
	pub const fn new(center: Point3<T>, radius: T) -> Sphere<T> {
		Sphere { center, radius }
	}
}

impl<T: Scalar> Sphere<T> {
	/// Bounds of the sphere.
	#[inline]
	pub fn bounds(&self) -> Bounds3<T> {
		Bounds3::point(self.center, Vec3::dup(self.radius))
	}
}

impl<T: Float> Sphere<T> {
	/// Surface area of the sphere.
	#[inline]
	pub fn area(&self) -> T {
		(T::TWO + T::TWO) * T::PI * self.radius * self.radius
	}
	/// Volume of the sphere.
	#[inline]
	pub fn volume(&self) -> T {
		(T::TWO + T::TWO) / (T::TWO + T::ONE) * T::PI * self.radius * self.radius * self.radius
	}
}

impl<T: Scalar> Lerp for Sphere<T> {
	type T = T;

	#[inline]
	fn lerp(self, target: Sphere<T>, t: T) -> Sphere<T> {
		Sphere {
			center: lerp(self.center, target.center, t),
			radius: lerp(self.radius, target.radius, t),
		}
	}
}

//----------------------------------------------------------------

#[cfg(feature = "urandom")]
impl<T> urandom::Distribution<Sphere<T>> for urandom::distr::StandardUniform where
	urandom::distr::StandardUniform: urandom::Distribution<T> + urandom::Distribution<Point3<T>>,
{
	#[inline]
	fn sample<R: urandom::Rng + ?Sized>(&self, rand: &mut urandom::Random<R>) -> Sphere<T> {
		let distr = urandom::distr::StandardUniform;
		let center = distr.sample(rand);
		let radius = distr.sample(rand);
		Sphere { center, radius }
	}
}

#[cfg(feature = "urandom")]
impl<T: urandom::distr::SampleUniform> urandom::distr::SampleUniform for Sphere<T> {
	type Sampler = Sphere<urandom::distr::Uniform<T>>;
}
#[cfg(feature = "urandom")]
impl<T: urandom::distr::SampleUniform> urandom::distr::UniformSampler<Sphere<T>> for Sphere<urandom::distr::Uniform<T>> where Point3<T>: urandom::distr::SampleUniform {
	#[inline]
	fn try_new(low: Sphere<T>, high: Sphere<T>) -> Result<Self, urandom::distr::UniformError> {
		let center = Point3::try_new(low.center, high.center)?;
		let radius = urandom::distr::Uniform::try_new(low.radius, high.radius)?;
		Ok(Sphere { center, radius })
	}
	#[inline]
	fn try_new_inclusive(low: Sphere<T>, high: Sphere<T>) -> Result<Self, urandom::distr::UniformError> where Self: Sized {
		let center = Point3::try_new_inclusive(low.center, high.center)?;
		let radius = urandom::distr::Uniform::try_new_inclusive(low.radius, high.radius)?;
		Ok(Sphere { center, radius })
	}
}
#[cfg(feature = "urandom")]
impl<T: urandom::distr::SampleUniform> urandom::Distribution<Sphere<T>> for Sphere<urandom::distr::Uniform<T>> {
	#[inline]
	fn sample<R: urandom::Rng + ?Sized>(&self, rand: &mut urandom::Random<R>) -> Sphere<T> {
		let center = self.center.sample(rand);
		let radius = self.radius.sample(rand);
		Sphere { center, radius }
	}
}

//----------------------------------------------------------------

/// A zero-radius sphere contains its center but produces no ray hits.
impl<T: Float> Trace3<T> for Sphere<T> {
	/// Returns whether `pt` is inside the sphere or on its surface.
	#[inline]
	fn inside(&self, pt: Point3<T>) -> bool {
		pt.distance_sqr(self.center) <= self.radius * self.radius
	}

	fn trace(&self, ray: &Ray3<T>) -> Option<Hit3<T>> {
		self.trace_filtered(ray, |_| true)
	}
}

impl<T: Float> Sphere<T> {
	// A capsule can reject the near intersection and still hit the far one.
	pub(super) fn trace_filtered(&self, ray: &Ray3<T>, accept: impl Fn(Point3<T>) -> bool) -> Option<Hit3<T>> {
		if self.radius == T::ZERO {
			return None;
		}

		let oc = self.center - ray.origin;
		let tc = oc.dot(ray.direction);

		// Subtract before squaring to preserve small offsets at large distances.
		let d2 = (oc - ray.direction * tc).len_sqr();
		let r2 = self.radius * self.radius;
		let t1c2 = r2 - d2;

		if !(t1c2 >= T::ZERO) {
			return None;
		}
		let t1c = t1c2.sqrt();

		let t1 = tc - t1c;
		let t2 = tc + t1c;

		if t1 > ray.distance.min && t1 <= ray.distance.max {
			let point = ray.at(t1);
			if accept(point) {
				let normal = (point - self.center) * (T::ONE / self.radius);
				return Some(Hit3 { point, distance: t1, normal, index: 0, side: HitSide::Entry });
			}
		}
		if t2 > ray.distance.min && t2 <= ray.distance.max {
			let point = ray.at(t2);
			if accept(point) {
				let normal = (self.center - point) * (T::ONE / self.radius);
				return Some(Hit3 { point, distance: t2, normal, index: 0, side: HitSide::Exit });
			}
		}
		return None;
	}
}
