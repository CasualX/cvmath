use super::*;

#[test]
fn test_cos_angle_rounding() {
	let a = Vec2(1.0f32, 53.0);
	let b = a * 79.0;
	assert_eq!(a.cos_angle(b), 1.0);
	assert_eq!(a.cos_angle(-b), -1.0);
	assert_eq!(a.angle(b), Angle::ZERO);
	assert_eq!(a.angle(-b), Angle::PI);
}

#[test]
fn test_slerp_rounding() {
	for v in [Vec2f(1.0, 1.0), Vec2f(1.0, 4.0)] {
		assert!(v.slerp(v, 0.5).all_close(v));
	}

	let v = Vec2f(1e8, 0.0);
	assert_eq!(v.slerp(Vec2f::X, 1.0), Vec2f::X);
}

#[test]
fn test_any_perp() {
	assert_eq!(Vec3f::ZERO.any_perp(), Vec3f::ZERO);
	for v in [Vec3d::X, Vec3d::Y, Vec3d::Z, Vec3d(1.0, -2.0, 3.0)] {
		let perp = v.any_perp();
		assert!(v.dot(perp).abs() < 1e-14);
		assert!(perp.len().is_close(1.0));
		assert_eq!(perp, (-v).any_perp());
	}
	assert_eq!(Vec2f::X.any_perp(), Vec2f::Y);
	assert_eq!(Vec4f::W.any_perp(), Vec4f::Y);
}

#[test]
fn test_slerp_zero() {
	let v = Vec3f(1.0, 2.0, 3.0);
	assert_eq!(Vec3f::ZERO.slerp(v, 0.25), v * 0.25);
	assert_eq!(v.slerp(Vec3f::ZERO, 0.25), v * 0.75);
}

#[test]
fn test_slerp_opposite() {
	for v in [Vec2f::X, Vec2f(1.0, 1.0), Vec2f(1.0, 4.0)] {
		assert!(v.slerp(-v, 0.0).all_close(v));
		assert!(v.slerp(-v, 1.0).all_close(-v));
		for t in [0.25, 0.5, 0.75] {
			let p = v.slerp(-v, t);
			assert!(p.len().is_close(v.len()));
			assert!(p.distance((-v).slerp(v, 1.0 - t)) < 1e-5);
		}
	}
	let a = Vec4d::W;
	let b = -a * 3.0;
	assert!(a.slerp(b, 0.5).all_close(a.any_perp() * 2.0));
}

#[test]
fn test_slerp_nearly_opposite() {
	let a = Vec3f::X;
	let b = Vec3f(-1.0, 0.0, -0.0001);
	// The dot rounds to -1, but the z component still determines the arc.
	assert!(a.slerp(b, 0.5).z < -0.999);
	assert!(a.slerp(b, 1.0).all_close(b));
}

#[test]
fn test_hsl_literals() {
	assert_eq!(Vec3!(hsl(0, 100%, 50%)), Vec3(255, 0, 0));
	assert_eq!(Vec3!(hsl(60, 100%, 50%)), Vec3(255, 255, 0));
	assert_eq!(Vec3!(hsl(120, 100%, 50%)), Vec3(0, 255, 0));
	assert_eq!(Vec3!(hsl(180, 100%, 50%)), Vec3(0, 255, 255));
	assert_eq!(Vec3!(hsl(240, 100%, 50%)), Vec3(0, 0, 255));
	assert_eq!(Vec3!(hsl(300, 100%, 50%)), Vec3(255, 0, 255));
	assert_eq!(Vec3!(hsl(360, 100%, 50%)), Vec3(255, 0, 0));

	assert_eq!(Vec3!(hsl(0, 0%, 50%)), Vec3::dup(128));
	assert_eq!(Vec3!(hsl(30, 100%, 0%)), Vec3::dup(0));
	assert_eq!(Vec3!(hsl(30, 100%, 100%)), Vec3::dup(255));
	assert_eq!(Vec3!(hsl(-30, 50%, 75%)), Vec3(223, 159, 191));
	assert_eq!(Vec3!(hsl(390, 125%, 50%)), Vec3(255, 128, 0));

	const HUE: f32 = 210.0;
	const COLOR: Vec4<u8> = Vec4!(hsla(HUE, 50.0%, 25.0%, 1.0 / 2.0));
	assert_eq!(COLOR, Vec4!(rgba(32, 64, 96, 0.5)));
	assert_eq!(Vec3!(hsla(210, 50%, 25%, 0.5)), Vec3!(rgba(32, 64, 96, 0.5)));
	assert_eq!(Vec3!(hsla(120, 100%, 50%, 0)), Vec3::ZERO);
	assert_eq!(Vec4!(hsla(120, 100%, 50%, 0)), Vec4(0, 255, 0, 0));
}

#[test]
fn test_fmt_parse() {
	assert_eq!(format!("{}", Vec2(1, 2)).parse::<Vec2<i32>>().unwrap(), Vec2(1, 2));
	assert_eq!(format!("{}", Vec3(-1, 0, 2)).parse::<Vec3<i32>>().unwrap(), Vec3(-1, 0, 2));
	assert_eq!(format!("{}", Vec4(3, -4, 5, -6)).parse::<Vec4<i32>>().unwrap(), Vec4(3, -4, 5, -6));

	let value = Vec3(1.25_f32, -2.5_f32, 0.125_f32);
	let parsed: Vec3<f32> = format!("{value:E}").parse().unwrap();
	assert_eq!(parsed, value);

	assert_eq!("1,2".parse::<Vec2<i32>>().unwrap(), Vec2(1, 2));
	assert_eq!("1, 2".parse::<Vec2<i32>>().unwrap(), Vec2(1, 2));
	assert_eq!("Vec2(1,2)".parse::<Vec2<i32>>().unwrap(), Vec2(1, 2));
	assert_eq!("Vec2(1, 2)".parse::<Vec2<i32>>().unwrap(), Vec2(1, 2));

	assert_eq!("Vec2(1, 2".parse::<Vec2<i32>>(), Err(ParseVecError::SyntaxError));
	let error = "Vec2 1".parse::<i32>().unwrap_err();
	assert_eq!("Vec2 1, 2)".parse::<Vec2<i32>>(), Err(ParseVecError::ParseValue(error)));
	assert_eq!("Vec2(".parse::<Vec2<i32>>(), Err(ParseVecError::SyntaxError));
}
