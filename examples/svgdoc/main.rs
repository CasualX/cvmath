// Generates the SVG for the documentation and serves as a simple example.
// Running this example updates the inline SVG images in the marked doc comments.

#![allow(dead_code)]

use cvmath::*;

mod line;

#[path = "../../src/shape2/tests/svgwriter.rs"]
mod writer;
use writer::SvgWriter;

const ARROW_SIZE: f32 = 8.0;

//----------------------------------------------------------------

fn main() {
	write_svg("src/vec.rs:LEN_HAT", &len_hat());
	write_svg("src/vec.rs:DISTANCE_HAT", &distance_hat());
	write_svg("src/vec.rs:LERP", &lerp());
	write_svg("src/vec.rs:SLERP", &slerp());
	write_svg("src/vec.rs:NLERP", &nlerp());
	write_svg("src/vec.rs:PROJECT_SCALAR", &project_scalar());
	write_svg("src/vec.rs:PROJECT", &project());
	write_svg("src/vec.rs:REJECT", &reject());
	write_svg("src/vec.rs:PROJECT_SAT", &project_sat());
	write_svg("src/vec.rs:REFLECT_2D", &reflect_2d());
	write_svg("src/vec.rs:COS_ANGLE", &cos_angle());
	write_svg("src/vec.rs:ANGLE", &angle());
	write_svg("src/vec.rs:POLAR_ANGLE", &polar_angle());
	write_svg("src/vec.rs:SIGNED_ANGLE_2D", &signed_angle_2d());
	write_svg("src/vec.rs:CROSS_2D", &cross_2d());
	write_svg("src/vec.rs:Y_INTERCEPT", &y_intercept());
	write_svg("src/vec.rs:X_INTERCEPT", &x_intercept());
	write_svg("src/vec.rs:CROSS_3D", &cross_3d());
	write_svg("src/vec.rs:SIGNED_ANGLE_3D", &signed_angle_3d());
	line::generate();
	write_svg("src/math/lerp.rs:SCALAR_LERP", &scalar_lerp());
	write_svg("src/math/scalar.rs:SCALAR_STEP", &scalar_step());
	write_svg("src/math/scalar.rs:SCALAR_SMOOTHSTEP", &scalar_smoothstep());
	write_svg("src/math/scalar.rs:SCALAR_SMOOTHERSTEP", &scalar_smootherstep());
}

fn write_svg(id: &str, svg: &str) {
	println!("{} {}", id, svg);
	let mut s = id.split(":"); // Split between file & tag
	// Read the file contents
	use std::io::{Read, Write};
	use std::fs::File;
	let path = s.next().unwrap();
	let contents = {
		let mut file = File::open(path).unwrap();
		let mut contents = String::new();
		file.read_to_string(&mut contents).unwrap();
		contents
	};
	// Replace the svg
	let tag = s.next().unwrap();
	let start = contents.find(&format!("<!--{}-->", tag)).unwrap();
	let end = start + contents[start..].find("\n").unwrap();
	let spliced = format!("{}<!--{}-->{}{}", &contents[..start], tag, svg, &contents[end..]);
	// Write the file contents back
	let mut file = File::create(path).unwrap();
	file.write_all(spliced.as_ref()).unwrap();
}

fn angle_arrow(svg: &mut SvgWriter, center: Point2<f32>, radius: f32, start: Angle<f32>, sweep: Angle<f32>, color: &str) {
	svg.circle_arc(Circle(center, radius), start, sweep).stroke(color).stroke_width(1.5);

	let radial = (start + sweep).vec2();
	let tip = center + radial * radius;
	let tangent = if sweep >= Angle::ZERO { radial.cw() } else { radial.ccw() };
	let back = tip - tangent.resize(7.0);
	svg.triangle(Triangle2::points(tip, back + radial * 3.0, back - radial * 3.0)).fill(color);
}

// SVG's y-axis points down, while cvmath diagrams use graphics coordinates with +y pointing up.
fn graph_vec(v: Vec2<f32>) -> Vec2<f32> {
	Vec2(v.x, -v.y)
}

fn graph_angle_vec(angle: Angle<f32>) -> Vec2<f32> {
	graph_vec(angle.vec2())
}

fn graph_angle_arrow(
	svg: &mut SvgWriter,
	center: Point2<f32>,
	radius: f32,
	start: Angle<f32>,
	sweep: Angle<f32>,
	color: &str,
) {
	angle_arrow(svg, center, radius, -start, -sweep, color);
}

fn ruler(svg: &mut SvgWriter, start: Point2<f32>, end: Point2<f32>, offset: f32, color: &str) {
	let normal = (end - start).resize(1.0).cw();
	let start = start + normal * offset;
	let end = end + normal * offset;
	let tick = normal * 3.75;

	svg.line(Line2(start, end)).stroke(color).stroke_width(1.5);
	svg.line(Line2(start - tick, start + tick)).stroke(color).stroke_width(1.5);
	svg.line(Line2(end - tick, end + tick)).stroke(color).stroke_width(1.5);
}

//----------------------------------------------------------------
// Drawing for len_hat

fn len_hat() -> String {
	let this = Point2(360.5, 20.0);
	let origin = Point2(40.0, 100.0);

	let vhat = Point2(this.x, origin.y);

	let mut svg = SvgWriter::new(420.0, 120.0);
	svg.arrow(origin, this, ARROW_SIZE).stroke("white");
	svg.arrow(origin, vhat, ARROW_SIZE).stroke("grey").stroke_width(0.5);
	svg.arrow(vhat, this, ARROW_SIZE).stroke("grey").stroke_width(0.5);
	svg.circle(Circle(origin, 2.0)).fill("white");
	svg.text(this + Vec2(5.0, 0.0), "this").fill("white");
	svg.text((origin + vhat) * 0.5 + Vec2(0.0, 15.0), "x").fill("grey");
	svg.text((vhat + this) * 0.5 + Vec2(5.0, 0.0), "y").fill("grey");
	svg.close()
}

//----------------------------------------------------------------
// Drawing for distance_hat

fn distance_hat() -> String {
	let this = Point2(40.0, 100.0);
	let to = Point2(360.5, 20.0);

	let vhat = Point2(to.x, this.y);

	let mut svg = SvgWriter::new(420.0, 120.0);
	svg.line(Line2(this, to)).stroke("white");
	svg.arrow(this, vhat, ARROW_SIZE).stroke("grey").stroke_width(0.5);
	svg.arrow(vhat, to, ARROW_SIZE).stroke("grey").stroke_width(0.5);
	svg.circle(Circle(this, 2.0)).fill("white");
	svg.circle(Circle(to, 2.0)).fill("white");
	svg.text(this + Vec2(-20.0, -10.0), "this").fill("white");
	svg.text(to + Vec2(5.0, 0.0), "to").fill("white");
	svg.text((this + vhat) * 0.5 + Vec2(0.0, 15.0), "x").fill("grey");
	svg.text((vhat + to) * 0.5 + Vec2(5.0, 0.0), "y").fill("grey");
	svg.close()
}

//----------------------------------------------------------------
// Drawing for lerp

fn lerp() -> String {
	let v1 = Point2(40.0, 100.0);
	let v2 = Point2(360.0, 20.0);

	let tgreen = 0.2;
	let vgreen = v1.lerp(v2, tgreen);

	let tblue = 0.5;
	let vblue = v1.lerp(v2, tblue);

	let mut svg = SvgWriter::new(400.0, 120.0);
	svg.line(Line2(v1, vgreen)).stroke("lime");
	svg.line(Line2(vgreen, vblue)).stroke("deepskyblue");
	svg.line(Line2(vblue, v2)).stroke("white");
	svg.circle(Circle(v1, 2.0)).fill("white");
	svg.circle(Circle(v2, 2.0)).fill("white");
	svg.circle(Circle(vgreen, 2.0)).fill("lime");
	svg.circle(Circle(vblue, 2.0)).fill("deepskyblue");
	svg.text(v1 - Vec2(20.0, 10.0), "self").fill("white");
	svg.text(v2 - Vec2(15.0, -20.0), "rhs").fill("white");
	svg.text(vgreen - Vec2(20.0, -20.0), "t = 0.2").fill("lime");
	svg.text(vblue - Vec2(20.0, -20.0), "t = 0.5").fill("deepskyblue");
	svg.close()
}

//----------------------------------------------------------------
// Drawing for slerp and nlerp

fn slerp_nlerp<F: Fn(Point2<f32>, Point2<f32>, f32) -> Point2<f32>>(f: F, name: &str) -> String {
	let v1 = Point2(100.0, 70.0);
	let v2 = Point2(300.0, 70.0);

	// Calculate circle center given two points and a radius
	let radius = 120.0;
	let vhalf = (v1 + v2) * 0.5;
	let vdist = v1.distance(v2);
	let vbase = (v2 - v1).cw().resize((radius * radius - vdist * vdist * 0.25f32).sqrt());
	let center = vhalf + vbase; // vhalf - vbase for the other solution

	// Calculate lerp
	let lerp = v1.lerp(v2, 0.75);

	// Calculate slerps
	let leg1 = v1 - center;
	let leg2 = v2 - center;
	let slerp = center + f(leg1, leg2, 0.75);
	let p1 = center + f(leg1, leg2, 0.25);
	let p2 = center + f(leg1, leg2, 0.5);
	let cstart = center + f(leg1, leg2, -0.1);
	let cend = center + f(leg1, leg2, 1.1);

	// Render time
	let mut svg = SvgWriter::new(400.0, 140.0);
	svg.arrow(center, v1, ARROW_SIZE).stroke("white").stroke_width(0.5);
	svg.arrow(center, v2, ARROW_SIZE).stroke("white").stroke_width(0.5);
	svg.arrow(center, p1, ARROW_SIZE).stroke("lime").stroke_width(0.25);
	svg.arrow(center, p2, ARROW_SIZE).stroke("lime").stroke_width(0.25);
	svg.arrow(center, slerp, ARROW_SIZE).stroke("lime");
	svg.arc(cstart, v1, radius).stroke("white").stroke_width(0.5);
	svg.arc(v1, slerp, radius).stroke("lime");
	svg.arc(slerp, v2, radius).stroke("white");
	svg.arc(v2, cend, radius).stroke("white").stroke_width(0.5);
	svg.line(Line2(v1, lerp)).stroke("deepskyblue").stroke_width(0.5);
	svg.circle(Circle(v1, 2.0)).fill("white");
	svg.circle(Circle(v2, 2.0)).fill("white");
	svg.circle(Circle(lerp, 2.0)).fill("deepskyblue");
	svg.circle(Circle(slerp, 2.0)).fill("lime");
	svg.text(p1 - Vec2(45.0, 5.0), "t = 0.25").fill("lime").font_size(10.0);
	svg.text(p2 - Vec2(20.0, 5.0), "t = 0.50").fill("lime").font_size(10.0);
	svg.text(slerp - Vec2(0.0, 5.0), "t = 0.75").fill("lime").font_size(10.0);
	svg.text(lerp - Vec2(20.0, -20.0), "lerp").fill("deepskyblue");
	svg.text(slerp - Vec2(60.0, -10.0), name).fill("lime");
	svg.text(v1 - Vec2(50.0, 0.0), "self").fill("white");
	svg.text(v2 - Vec2(-10.0, 0.0), "rhs").fill("white");
	svg.close()
}

fn slerp() -> String {
	slerp_nlerp(Point2::slerp, "slerp")
}
fn nlerp() -> String {
	slerp_nlerp(Point2::nlerp, "nlerp")
}

//----------------------------------------------------------------
// Drawing for project_scalar

fn project_scalar() -> String {
	let v = Point2(360.0, 120.0);
	let this = Point2(200.0, 20.0);
	let origin = Point2(40.0, 160.0);

	let p = origin + (this - origin).project(v - origin);

	// Calculate the right angle symbol
	let ra = (v - origin).resize(20.0);
	let pra1 = p - ra;
	let pra2 = pra1 + ra.ccw();
	let pra3 = pra2 + ra;

	// Render time
	let mut svg = SvgWriter::new(400.0, 200.0);
	svg.arrow(origin, this, ARROW_SIZE).stroke("white");
	svg.arrow(origin, v, ARROW_SIZE).stroke("white");
	svg.circle(Circle(origin, 2.0)).fill("white");
	svg.line(Line2(p, this)).stroke("white").stroke_dasharray(&[5.0, 5.0]).stroke_width(0.5);
	svg.line(Line2(pra1, pra2)).stroke("white").stroke_width(0.5);
	svg.line(Line2(pra2, pra3)).stroke("white").stroke_width(0.5);
	ruler(&mut svg, origin, p, 15.0, "red");
	svg.text(this + Vec2(5.0, 5.0), "self").fill("white");
	svg.text(v + Vec2(-20.0, 22.0), "v").fill("white");
	svg.close()
}

//----------------------------------------------------------------
// Drawing for project

fn project() -> String {
	let v = Point2(360.0, 120.0);
	let this = Point2(200.0, 20.0);
	let origin = Point2(40.0, 160.0);

	let p = origin + (this - origin).project(v - origin);

	// Calculate the right angle symbol
	let ra = (v - origin).resize(20.0);
	let pra1 = p - ra;
	let pra2 = pra1 + ra.ccw();
	let pra3 = pra2 + ra;

	// Render time
	let mut svg = SvgWriter::new(400.0, 200.0);
	svg.arrow(origin, this, ARROW_SIZE).stroke("white");
	svg.arrow(origin, v, ARROW_SIZE).stroke("white");
	svg.line(Line2(p, this)).stroke("white").stroke_dasharray(&[5.0, 5.0]).stroke_width(0.5);
	svg.line(Line2(pra1, pra2)).stroke("white").stroke_width(0.5);
	svg.line(Line2(pra2, pra3)).stroke("white").stroke_width(0.5);
	svg.arrow(origin, p, ARROW_SIZE).stroke("red").stroke_width(1.5);
	svg.circle(Circle(origin, 2.0)).fill("white");
	svg.text(this + Vec2(5.0, 5.0), "self").fill("white");
	svg.text(v + Vec2(-20.0, 22.0), "v").fill("white");
	svg.text(p + Vec2(5.0, 20.0), "result").fill("red");
	svg.close()
}

//----------------------------------------------------------------
// Drawing for reject

fn reject() -> String {
	let axis = Point2(360.0, 120.0);
	let this = Point2(220.0, 20.0);
	let origin = Point2(60.0, 160.0);

	let p = origin + (this - origin).project(axis - origin);
	let result = origin + (this - origin).reject(axis - origin);

	// Render time
	let mut svg = SvgWriter::new(400.0, 200.0);
	svg.arrow(origin, this, ARROW_SIZE).stroke("white");
	svg.arrow(origin, axis, ARROW_SIZE).stroke("white");
	svg.line(Line2(origin, p)).stroke("grey").stroke_width(0.5);
	svg.line(Line2(p, this)).stroke("red").stroke_dasharray(&[5.0, 5.0]).stroke_width(0.5);
	svg.line(Line2(result, this)).stroke("grey").stroke_dasharray(&[5.0, 5.0]).stroke_width(0.5);
	svg.arrow(origin, result, ARROW_SIZE).stroke("red").stroke_width(1.5);
	svg.circle(Circle(origin, 2.0)).fill("white");
	svg.circle(Circle(p, 2.0)).fill("grey");
	svg.text(this + Vec2(5.0, 5.0), "self").fill("white");
	svg.text(axis + Vec2(-35.0, 22.0), "axis").fill("white");
	svg.text(p + Vec2(5.0, 18.0), "project").fill("grey");
	svg.text(result + Vec2(5.0, 5.0), "result").fill("red");
	svg.close()
}

//----------------------------------------------------------------
// Drawing for project_sat

fn project_sat() -> String {
	let origin = Point2(40.0, 160.0);
	let v = Point2(235.0, 115.0);
	let this = Point2(330.0, 25.0);
	let p = origin + (this - origin).project(v - origin);

	let mut svg = SvgWriter::new(400.0, 200.0);
	svg.line(Line2(origin, p)).stroke("grey").stroke_dasharray(&[5.0, 5.0]).stroke_width(0.5);
	svg.arrow(origin, this, ARROW_SIZE).stroke("white");
	svg.line(Line2(p, this)).stroke("white").stroke_dasharray(&[5.0, 5.0]).stroke_width(0.5);
	svg.circle(Circle(p, 2.0)).fill("grey");
	svg.arrow(origin, v, ARROW_SIZE).stroke("red").stroke_width(1.5);
	svg.circle(Circle(origin, 2.0)).fill("white");
	svg.text(this + Vec2(5.0, 5.0), "self").fill("white");
	svg.text(v + Vec2(-15.0, 22.0), "v = result").fill("red");
	svg.text(p + Vec2(-75.0, 20.0), "unclamped").fill("grey");
	svg.close()
}

//----------------------------------------------------------------
// Drawing for reflect

fn reflect_2d() -> String {
	// Calculate data
	let v = Vec2 { x: 10.0, y: 2.5 };
	let this = Vec2 { x: 4.0, y: 4.0 };
	let p = this.project(v);
	let pv = p - this;
	let result = p + pv;
	let origin = Vec2::ZERO;

	// Visualize data
	let transform = Transform2::translation(Vec2(40.0f32, 120.0f32)) * Mat2::scaling(Vec2(25.0, -25.0));
	let this = transform * this;
	let v = transform * v;
	let p = transform * p;
	let pv = transform * pv;
	let result = transform * result;
	let origin = transform * origin;

	let mut svg = SvgWriter::new(400.0, 200.0);
	svg.line(Line2(this, result)).stroke("white").stroke_width(0.5).stroke_dasharray(&[5.0, 5.0]);
	svg.line(Line2(p, pv)).stroke("white").stroke_width(0.5).stroke_dasharray(&[5.0, 5.0]);
	svg.line(Line2(pv, result)).stroke("white").stroke_width(0.5).stroke_dasharray(&[5.0, 5.0]);
	svg.arrow(origin, v, ARROW_SIZE).stroke("white");
	svg.arrow(origin, this, ARROW_SIZE).stroke("white");
	svg.arrow(origin, result, ARROW_SIZE).stroke("red");
	svg.circle(Circle(p, 2.0)).fill("white");
	svg.text(v, "v").fill("white");
	svg.text(this, "self").fill("white");
	svg.text(p + Vec2(8.0, 10.0), "p").fill("white");
	svg.text(result, "result").fill("red");
	svg.text(p.lerp(pv, 0.9) + Vec2(-15.0, -5.0), "-self").fill("white");
	svg.text(pv.lerp(result, 0.8) + Vec2(0.0, 15.0), "+p").fill("white");
	svg.close()
}

//----------------------------------------------------------------
// Drawing for cos_angle

fn cos_angle() -> String {
	let origin = Point2(170.0, 165.0);
	let radius = 140.0;
	let self_angle = deg(50.0);
	let this = origin + graph_angle_vec(self_angle) * radius;
	let rhs = origin + Vec2(radius, 0.0);
	let p = Point2(this.x, origin.y);

	let mut svg = SvgWriter::new(400.0, 205.0);
	svg.arrow(origin, rhs, ARROW_SIZE).stroke("grey");
	svg.arrow(origin, this, ARROW_SIZE).stroke("white");
	svg.line(Line2(this, p)).stroke("grey").stroke_dasharray(&[5.0, 5.0]).stroke_width(0.5);
	svg.line(Line2(origin, p)).stroke("red").stroke_width(1.5);
	graph_angle_arrow(&mut svg, origin, 48.0, Angle::ZERO, self_angle, "red");
	svg.circle(Circle(origin, 2.0)).fill("white");
	svg.text(this + Vec2(-10.0, -8.0), "self").fill("white");
	svg.text(rhs + Vec2(5.0, 5.0), "rhs").fill("grey");
	svg.text(Point2(20.0, 25.0), "|self| = |rhs| = 1").fill("grey").font_size(11.0);
	svg.text(origin + Vec2(35.0, 20.0), "cos θ").fill("red");
	svg.text(origin + graph_angle_vec(self_angle * 0.5) * 70.0, "θ").fill("red");
	svg.close()
}

//----------------------------------------------------------------
// Drawing for angle

fn angle() -> String {
	let origin = Point2(80.0, 170.0);
	let lhs_angle = deg(15.0);
	let rhs_angle = deg(65.0);
	let lhs = origin + graph_angle_vec(lhs_angle) * 245.0;
	let rhs = origin + graph_angle_vec(rhs_angle) * 150.0;

	let mut svg = SvgWriter::new(400.0, 200.0);
	svg.arrow(origin, lhs, ARROW_SIZE).stroke("white");
	svg.arrow(origin, rhs, ARROW_SIZE).stroke("white");
	graph_angle_arrow(&mut svg, origin, 58.0, lhs_angle, rhs_angle - lhs_angle, "red");
	svg.circle(Circle(origin, 2.0)).fill("white");
	svg.text(lhs + Vec2(5.0, 5.0), "self").fill("white");
	svg.text(rhs + Vec2(-10.0, -8.0), "rhs").fill("white");
	svg.text(origin + graph_angle_vec((lhs_angle + rhs_angle) * 0.5) * 78.0, "θ").fill("red");
	svg.close()
}

//----------------------------------------------------------------
// Drawing for polar_angle

fn polar_angle() -> String {
	let origin = Point2(80.0, 160.0);
	let theta = deg(35.0);
	let this = origin + graph_angle_vec(theta) * 210.0;

	let mut svg = SvgWriter::new(400.0, 200.0);
	svg.arrow(origin, Point2(360.0, origin.y), ARROW_SIZE).stroke("grey").stroke_width(0.5);
	svg.arrow(origin, Point2(origin.x, 20.0), ARROW_SIZE).stroke("grey").stroke_width(0.5);
	svg.arrow(origin, this, ARROW_SIZE).stroke("white");
	graph_angle_arrow(&mut svg, origin, 75.0, Angle::ZERO, theta, "red");
	svg.circle(Circle(origin, 2.0)).fill("white");
	svg.text(Point2(340.0, origin.y + 18.0), "+x").fill("grey");
	svg.text(Point2(origin.x + 8.0, 25.0), "+y").fill("grey");
	svg.text(this + Vec2(5.0, 5.0), "self").fill("white");
	svg.text(origin + graph_angle_vec(theta * 0.5) * 95.0, "θ").fill("red");
	svg.close()
}

//----------------------------------------------------------------
// Drawing for signed_angle in 2D

fn signed_angle_2d() -> String {
	let origin = Point2(180.0, 105.0);
	let self_angle = deg(-25.0);
	let rhs_angle = deg(42.0);
	let this = origin + graph_angle_vec(self_angle) * 110.0;
	let rhs = origin + graph_angle_vec(rhs_angle) * 110.0;

	let mut svg = SvgWriter::new(400.0, 210.0);
	svg.arrow(origin, this, ARROW_SIZE).stroke("white");
	svg.arrow(origin, rhs, ARROW_SIZE).stroke("white");
	graph_angle_arrow(&mut svg, origin, 58.0, self_angle, rhs_angle - self_angle, "red");
	svg.circle(Circle(origin, 2.0)).fill("white");
	svg.text(this + Vec2(5.0, 15.0), "self").fill("white");
	svg.text(rhs + Vec2(10.0, 6.0), "rhs").fill("white");
	svg.text(origin + graph_angle_vec((self_angle + rhs_angle) * 0.5) * 82.0, "+θ").fill("red");
	svg.text(Point2(25.0, 195.0), "reverse order gives −θ").fill("grey").font_size(11.0);
	svg.close()
}

//----------------------------------------------------------------
// Drawing for cross in 2D

fn cross_2d() -> String {
	let origin = Point2(55.0, 160.0);
	let lhs = origin + graph_vec(Vec2(180.0, -15.0));
	let rhs = origin + graph_vec(Vec2(95.0, 105.0));
	let sum = lhs + (rhs - origin);

	let mut svg = SvgWriter::new(400.0, 210.0);
	svg.triangle(Triangle2::points(origin, lhs, sum)).fill("red").fill_opacity(0.12);
	svg.triangle(Triangle2::points(origin, rhs, sum)).fill("red").fill_opacity(0.12);
	svg.line(Line2(lhs, sum)).stroke("red").stroke_dasharray(&[5.0, 5.0]).stroke_width(0.5);
	svg.line(Line2(rhs, sum)).stroke("red").stroke_dasharray(&[5.0, 5.0]).stroke_width(0.5);
	svg.arrow(origin, lhs, ARROW_SIZE).stroke("white");
	svg.arrow(origin, rhs, ARROW_SIZE).stroke("white");
	svg.circle(Circle(origin, 2.0)).fill("white");
	svg.text(lhs + Vec2(5.0, 15.0), "self").fill("white");
	svg.text(rhs + Vec2(-15.0, -8.0), "rhs").fill("white");
	svg.text(Point2(210.0, 25.0), "signed area = self × rhs").fill("red").font_size(11.0);
	svg.close()
}

//----------------------------------------------------------------
// Drawing for y_intercept

fn y_intercept() -> String {
	let origin = Point2(55.0, 175.0);
	let this = Point2(325.0, 40.0);
	let x = 205.0;
	let p = origin.lerp(this, (x - origin.x) / (this.x - origin.x));
	let axis = Point2(p.x, origin.y);

	let mut svg = SvgWriter::new(400.0, 210.0);
	svg.arrow(origin, Point2(375.0, origin.y), ARROW_SIZE).stroke("grey").stroke_width(0.5);
	svg.arrow(origin, Point2(origin.x, 15.0), ARROW_SIZE).stroke("grey").stroke_width(0.5);
	svg.line(Line2(Point2(x, 25.0), Point2(x, 190.0))).stroke("grey").stroke_dasharray(&[5.0, 5.0]);
	svg.arrow(origin, this, ARROW_SIZE).stroke("white");
	ruler(&mut svg, axis, p, 0.0, "red");
	svg.circle(Circle(p, 3.0)).fill("red");
	svg.text(Point2(350.0, 195.0), "+x").fill("grey");
	svg.text(Point2(65.0, 20.0), "+y").fill("grey");
	svg.text(this + Vec2(5.0, 5.0), "self").fill("white");
	svg.text(p + Vec2(12.0, -8.0), "x = constant").fill("grey").font_size(11.0);
	svg.text(Point2(x + 12.0, (origin.y + p.y) * 0.5), "result = y").fill("red").font_size(11.0);
	svg.close()
}

//----------------------------------------------------------------
// Drawing for x_intercept

fn x_intercept() -> String {
	let origin = Point2(55.0, 175.0);
	let this = Point2(235.0, 25.0);
	let y = 85.0;
	let p = origin.lerp(this, (origin.y - y) / (origin.y - this.y));
	let axis = Point2(origin.x, p.y);

	let mut svg = SvgWriter::new(400.0, 210.0);
	svg.arrow(origin, Point2(375.0, origin.y), ARROW_SIZE).stroke("grey").stroke_width(0.5);
	svg.arrow(origin, Point2(origin.x, 15.0), ARROW_SIZE).stroke("grey").stroke_width(0.5);
	svg.line(Line2(Point2(40.0, y), Point2(360.0, y))).stroke("grey").stroke_dasharray(&[5.0, 5.0]);
	svg.arrow(origin, this, ARROW_SIZE).stroke("white");
	ruler(&mut svg, axis, p, 0.0, "red");
	svg.circle(Circle(p, 3.0)).fill("red");
	svg.text(Point2(350.0, 195.0), "+x").fill("grey");
	svg.text(Point2(65.0, 20.0), "+y").fill("grey");
	svg.text(this + Vec2(5.0, 5.0), "self").fill("white");
	svg.text(p + Vec2(12.0, -8.0), "y = constant").fill("grey").font_size(11.0);
	svg.text(Point2((origin.x + p.x) * 0.5 - 28.0, y + 22.0), "result = x").fill("red").font_size(11.0);
	svg.close()
}

//----------------------------------------------------------------
// Drawing for cross in 3D

fn cross_3d() -> String {
	let origin = Point2(190.0, 155.0);
	let lhs = Point2(340.0, 178.0);
	let rhs = Point2(105.0, 80.0);
	let sum = lhs + (rhs - origin);
	let cross = Point2(190.0, 20.0);

	let mut svg = SvgWriter::new(400.0, 210.0);
	svg.triangle(Triangle2::points(origin, lhs, sum)).fill("grey").fill_opacity(0.12);
	svg.triangle(Triangle2::points(origin, rhs, sum)).fill("grey").fill_opacity(0.12);
	svg.line(Line2(lhs, sum)).stroke("grey").stroke_dasharray(&[5.0, 5.0]).stroke_width(0.5);
	svg.line(Line2(rhs, sum)).stroke("grey").stroke_dasharray(&[5.0, 5.0]).stroke_width(0.5);
	svg.arrow(origin, lhs, ARROW_SIZE).stroke("white");
	svg.arrow(origin, rhs, ARROW_SIZE).stroke("white");
	svg.arrow(origin, cross, ARROW_SIZE).stroke("red").stroke_width(1.5);
	svg.circle(Circle(origin, 2.0)).fill("white");
	svg.text(lhs + Vec2(5.0, 5.0), "self").fill("white");
	svg.text(rhs + Vec2(-25.0, -8.0), "rhs").fill("white");
	svg.text(cross + Vec2(8.0, 5.0), "self × rhs").fill("red");
	svg.text(Point2(210.0, 145.0), "right-hand rule").fill("grey").font_size(11.0);
	svg.close()
}

//----------------------------------------------------------------
// Drawing for signed_angle in 3D

fn signed_angle_3d() -> String {
	let center = Point2(200.0, 125.0);
	let rx = 145.0;
	let ry = 48.0;
	let self_angle = deg(10.0);
	let rhs_angle = deg(135.0);
	let point = |angle: Angle<f32>| Point2(
		center.x + graph_angle_vec(angle).x * rx,
		center.y + graph_angle_vec(angle).y * ry,
	);
	let this = point(self_angle);
	let rhs = point(rhs_angle);

	let mut svg = SvgWriter::new(400.0, 220.0);
	svg.polyline((0..=64).map(|i| point(deg(i as f32 * 360.0 / 64.0))))
		.stroke("grey").stroke_dasharray(&[5.0, 5.0]).stroke_width(0.5).fill("none");
	svg.arrow(center, this, ARROW_SIZE).stroke("white");
	svg.arrow(center, rhs, ARROW_SIZE).stroke("white");
	svg.arrow(center, Point2(center.x, 20.0), ARROW_SIZE).stroke("white");

	let sweep = rhs_angle - self_angle;
	svg.polyline((0..=32).map(|i| point(self_angle + sweep * (i as f32 / 32.0))))
		.stroke("red").stroke_width(1.5).fill("none");
	let tangent = Vec2(-rhs_angle.sin() * rx, -rhs_angle.cos() * ry).norm();
	let back = rhs - tangent * 8.0;
	let normal = tangent.ccw();
	svg.triangle(Triangle2::points(rhs, back + normal * 3.0, back - normal * 3.0)).fill("red");

	svg.circle(Circle(center, 2.0)).fill("white");
	svg.text(this + Vec2(5.0, 12.0), "self").fill("white");
	svg.text(rhs + Vec2(-25.0, -8.0), "rhs").fill("white");
	svg.text(Point2(center.x + 8.0, 25.0), "+axis").fill("white");
	svg.text(Point2(215.0, 195.0), "+θ around axis").fill("red");
	svg.close()
}

//----------------------------------------------------------------
// Drawing for scalar lerp

fn scalar_lerp() -> String {
	let a = 40.0;
	let b = 380.0;
	let p1 = cvmath::lerp(a, b, 0.25);
	let p2 = cvmath::lerp(a, b, 0.5);
	let y = 40.0;

	let mut svg = SvgWriter::new(420.0, 80.0);
	svg.line(Line2(Point2(a, y), Point2(b, y))).stroke("white");
	svg.circle(Circle(Point2(a, y), 2.0)).fill("white");
	svg.circle(Circle(Point2(b, y), 2.0)).fill("white");
	svg.text(Point2(a - 4.0, y + 20.0), "a").fill("white");
	svg.text(Point2(b - 4.0, y + 20.0), "b").fill("white");
	svg.circle(Circle(Point2(p1, y), 2.0)).fill("lime");
	svg.text(Point2(p1 - 12.0, y - 15.0), "t = 0.25").fill("lime");
	svg.circle(Circle(Point2(p2, y), 2.0)).fill("deepskyblue");
	svg.text(Point2(p2 - 12.0, y - 15.0), "t = 0.5").fill("deepskyblue");
	svg.close()
}

//----------------------------------------------------------------
// Drawing for scalar step

fn scalar_step() -> String {
	let x1 = 40.0;
	let xc = 200.0;
	let x2 = 380.0;
	let y1 = 120.0;
	let y2 = 20.0;

	let mut svg = SvgWriter::new(420.0, 140.0);
	svg.text(Point2(10.0, y1), "0").fill("white");
	svg.text(Point2(10.0, y2), "1").fill("white");
	svg.line(Line2(Point2(x1, y1), Point2(xc, y1))).stroke("white");
	svg.line(Line2(Point2(xc, y1), Point2(xc, y2))).stroke("grey").stroke_dasharray(&[5.0, 5.0]);
	svg.line(Line2(Point2(xc, y2), Point2(x2, y2))).stroke("white");
	svg.text(Point2(xc + 40.0, y2 + 15.0), "x ≥ edge").fill("white");
	svg.text(Point2(xc - 100.0, y1 + 15.0), "x < edge").fill("white");
	svg.close()
}

//----------------------------------------------------------------
// Drawing for scalar smooth(er)step

fn scalar_smoothstep() -> String {
	let x1 = 40.0;
	let edge0 = 120.0;
	let edge1 = 320.0;
	let x2 = 380.0;
	let y1 = 120.0;
	let y2 = 20.0;

	let mut svg = SvgWriter::new(420.0, 140.0);
	svg.text(Point2(10.0, y1), "0").fill("white");
	svg.text(Point2(10.0, y2), "1").fill("white");
	svg.line(Line2(Point2(edge0, y1), Point2(edge0, y2))).stroke("grey").stroke_dasharray(&[5.0, 5.0]);
	svg.line(Line2(Point2(edge1, y1), Point2(edge1, y2))).stroke("grey").stroke_dasharray(&[5.0, 5.0]);
	svg.line(Line2(Point2(x1, y1), Point2(edge0, y1))).stroke("white");
	// svg.line(Line2(Point2(edge0, y1), Point2(edge1, y2))).stroke("white");
	svg.polyline((0..=100).map(|i| Point2(
		cvmath::lerp(edge0, edge1, i as f32 / 100.0),
		cvmath::lerp(y1, y2, smoothstep(0.0, 1.0, i as f32 / 100.0))
	))).stroke("white").fill("none").stroke_width(1.5);
	svg.line(Line2(Point2(edge1, y2), Point2(x2, y2))).stroke("white");
	svg.text(Point2(edge0 - 20.0, y1 + 15.0), "edge0").fill("white");
	svg.text(Point2(edge1 - 20.0, y1 + 15.0), "edge1").fill("white");
	svg.close()
}

fn scalar_smootherstep() -> String {
	let x1 = 40.0;
	let edge0 = 120.0;
	let edge1 = 320.0;
	let x2 = 380.0;
	let y1 = 120.0;
	let y2 = 20.0;

	let mut svg = SvgWriter::new(420.0, 140.0);
	svg.text(Point2(10.0, y1), "0").fill("white");
	svg.text(Point2(10.0, y2), "1").fill("white");
	svg.line(Line2(Point2(edge0, y1), Point2(edge0, y2))).stroke("grey").stroke_dasharray(&[5.0, 5.0]);
	svg.line(Line2(Point2(edge1, y1), Point2(edge1, y2))).stroke("grey").stroke_dasharray(&[5.0, 5.0]);
	svg.line(Line2(Point2(x1, y1), Point2(edge0, y1))).stroke("white");
	// svg.line(Line2(Point2(edge0, y1), Point2(edge1, y2))).stroke("white");
	svg.polyline((0..=100).map(|i| Point2(
		cvmath::lerp(edge0, edge1, i as f32 / 100.0),
		cvmath::lerp(y1, y2, smootherstep(0.0, 1.0, i as f32 / 100.0))
	))).stroke("white").fill("none").stroke_width(1.5);
	svg.line(Line2(Point2(edge1, y2), Point2(x2, y2))).stroke("white");
	svg.text(Point2(edge0 - 20.0, y1 + 15.0), "edge0").fill("white");
	svg.text(Point2(edge1 - 20.0, y1 + 15.0), "edge1").fill("white");
	svg.close()
}
