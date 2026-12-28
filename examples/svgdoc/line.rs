use super::*;

pub fn generate() {
	write_svg("src/shape2/line.rs:LINE2_PINCH", &line2_pinch());
	write_svg("src/shape2/line.rs:LINE2_DELTA", &line2_delta());
	write_svg("src/shape2/line.rs:LINE2_BOUNDS", &line2_bounds());
	write_svg("src/shape2/line.rs:LINE2_PROJECT", &line2_projection(false));
	write_svg("src/shape2/line.rs:LINE2_DISTANCE", &line2_projection(true));
	write_svg("src/shape2/line.rs:LINE2_PLANE", &line2_plane());
	write_svg("src/shape2/line.rs:LINE2_INTERSECT", &line2_intersect());
	write_svg("src/shape2/plane.rs:PLANE2", &plane2());
	write_svg("src/shape2/plane.rs:PLANE2_INTERSECT_LINE", &plane2_intersect_line());
	write_svg("src/shape2/plane.rs:PLANE2_INTERSECT", &plane2_intersect());
}

fn draw_segment(svg: &mut SvgWriter, line: Line2<f32>) {
	svg.line(line).stroke("currentColor").stroke_width(1.5);
	svg.circle(Circle(line.start, 2.5)).fill("currentColor");
	svg.circle(Circle(line.end, 2.5)).fill("currentColor");
}

fn line2_pinch() -> String {
	let line = Line2(Point2(40.0, 125.0), Point2(360.0, 95.0));
	let pt = Point2(180.0, 30.0);
	let (first, second) = line.pinch(pt);

	let mut svg = SvgWriter::new(400.0, 160.0);
	svg.line(line).stroke("grey").stroke_dasharray(&[5.0, 5.0]);
	for (part, name) in [(first, "first"), (second, "second")] {
		svg.line(part).stroke("red").stroke_width(1.5);
		svg.text((part.start + part.end) * 0.5 + Vec2(-28.0, -22.0), name).fill("red");
	}
	svg.circle(Circle(line.start, 2.5)).fill("currentColor");
	svg.circle(Circle(line.end, 2.5)).fill("currentColor");
	svg.circle(Circle(pt, 3.5)).fill("red");
	svg.text(line.start + Vec2(-20.0, 22.0), "start").fill("currentColor");
	svg.text(line.end + Vec2(-12.0, 22.0), "end").fill("currentColor");
	svg.text(pt + Vec2(-10.0, -12.0), "pt").fill("currentColor");
	svg.close()
}

fn line2_delta() -> String {
	let line = Line2(Point2(40.0, 115.0), Point2(320.0, 25.0));
	let delta = line.delta();
	let corner = line.start + Vec2(delta.x, 0.0);

	let mut svg = SvgWriter::new(400.0, 150.0);
	svg.polyline([line.start, corner, line.end]).fill("none").stroke("grey").stroke_dasharray(&[5.0, 5.0]);
	svg.arrow(line.start, line.end, ARROW_SIZE).stroke("red").stroke_width(1.5);
	svg.circle(Circle(line.start, 2.5)).fill("currentColor");
	svg.circle(Circle(line.end, 2.5)).fill("currentColor");
	svg.text(line.start + Vec2(-20.0, 22.0), "start").fill("currentColor");
	svg.text(line.end + Vec2(9.0, 5.0), "end").fill("currentColor");
	svg.text(line.start + delta * 0.5 + Vec2(-24.0, -16.0), "delta").fill("red");
	svg.text((line.start + corner) * 0.5 + Vec2(-30.0, 22.0), "delta.x").fill("currentColor").font_size(14.0);
	svg.text((corner + line.end) * 0.5 + Vec2(9.0, 5.0), "delta.y").fill("currentColor").font_size(14.0);
	svg.close()
}

fn line2_bounds() -> String {
	let line = Line2(Point2(55.0, 30.0), Point2(345.0, 140.0));
	let bounds = line.bounds();
	let mut svg = SvgWriter::new(400.0, 170.0);
	svg.rect(bounds).stroke("red").fill("red").fill_opacity(0.08);
	draw_segment(&mut svg, line);
	svg.text(line.start + Vec2(-24.0, -10.0), "start").fill("currentColor");
	svg.text(line.end + Vec2(-15.0, 21.0), "end").fill("currentColor");
	// SVG's y-axis is inverted, so the minimum corner is at the bottom left.
	let mins = Point2(bounds.mins.x, bounds.maxs.y);
	let maxs = Point2(bounds.maxs.x, bounds.mins.y);
	svg.circle(Circle(mins, 3.0)).fill("red");
	svg.circle(Circle(maxs, 3.0)).fill("red");
	svg.text(mins + Vec2(-18.0, 21.0), "mins").fill("red");
	svg.text(maxs + Vec2(-18.0, -10.0), "maxs").fill("red");
	svg.close()
}

fn line2_projection(show_distance: bool) -> String {
	let line = Line2(Point2(40.0, 160.0), Point2(360.0, 80.0));
	let pt = Point2(175.0, 20.0);
	let p = line.project(pt);
	let along = line.delta().resize(12.0);
	let normal = (pt - p).resize(12.0);

	let mut svg = SvgWriter::new(400.0, 195.0);
	draw_segment(&mut svg, line);
	svg.text(line.start + Vec2(-20.0, 22.0), "start").fill("currentColor");
	svg.text(line.end + Vec2(-12.0, 22.0), "end").fill("currentColor");
	svg.polyline([p - along, p - along + normal, p + normal]).stroke("grey").fill("none");
	if show_distance {
		svg.line(Line2(pt, p)).stroke("red").stroke_width(1.5);
		svg.text((pt + p) * 0.5 + Vec2(12.0, 4.0), "distance").fill("red");
		svg.circle(Circle(p, 2.5)).fill("currentColor");
		svg.text(p + Vec2(-15.0, 24.0), "project(pt)").fill("currentColor");
	}
	else {
		svg.line(Line2(pt, p)).stroke("grey").stroke_dasharray(&[5.0, 5.0]);
		svg.circle(Circle(p, 4.0)).fill("red");
		svg.text(p + Vec2(-15.0, 24.0), "result").fill("red");
	}
	svg.circle(Circle(pt, 2.5)).fill("currentColor");
	svg.text(pt + Vec2(9.0, 4.0), "pt").fill("currentColor");
	svg.close()
}

fn line2_plane() -> String {
	let point = |x, y| Point2(x, y).cast::<f32>();
	let line = Line2(point(1, 3), point(7, 3));
	let plane = line.plane();
	let screen = |pt| Point2(36.0, 260.0) + graph_vec(pt) * 40.0;
	let start = screen(line.start);
	let end = screen(line.end);
	let mid = (start + end) * 0.5;
	let tip = mid + graph_vec(plane.normal) * 40.0;

	let mut svg = SvgWriter::new(440.0, 290.0);
	let left = screen(point(0, 3));
	let right = screen(point(9, 3));
	svg.rect(Bounds2(left, screen(point(9, 0)))).fill("currentColor").fill_opacity(0.08);
	line2_axes(&mut svg, screen, 1..=8, 1..=5);
	svg.line(Line2(left, right)).stroke("grey").stroke_dasharray(&[5.0, 5.0]);
	svg.arrow(start, end, ARROW_SIZE).stroke("currentColor").stroke_width(1.5);
	svg.circle(Circle(start, 2.5)).fill("currentColor");
	svg.circle(Circle(end, 2.5)).fill("currentColor");
	svg.arrow(mid, tip, ARROW_SIZE).stroke("red").stroke_width(1.5);
	svg.text(tip + Vec2(-29.0, -10.0), "normal").fill("red");
	svg.text(start + Vec2(-20.0, 22.0), &format!("start ({})", line.start)).fill("currentColor").font_size(14.0);
	svg.text(end + Vec2(-30.0, 22.0), &format!("end ({})", line.end)).fill("currentColor").font_size(14.0);
	for pt in [point(6, 1), point(6, 5)] {
		let side = if plane.inside(pt) { "inside (right)" } else { "outside (left)" };
		let pos = screen(pt);
		svg.text(Point2(52.0, pos.y + 5.0), side).fill("currentColor").font_size(14.0);
		svg.circle(Circle(pos, 3.0)).fill("currentColor");
		svg.text(pos + Vec2(9.0, 5.0), &format!("({pt})")).fill("currentColor").font_size(14.0);
	}
	svg.close()
}

fn line2_axes(
	svg: &mut SvgWriter,
	screen: impl Fn(Point2<f32>) -> Point2<f32>,
	xs: std::ops::RangeInclusive<i32>,
	ys: std::ops::RangeInclusive<i32>,
) {
	let x_axis = screen(Point2(*xs.end() as f32 + 1.25, 0.0));
	let y_axis = screen(Point2(0.0, *ys.end() as f32 + 1.0));
	svg.arrow(screen(Point2((*xs.start() - 1) as f32, 0.0)), x_axis, ARROW_SIZE).stroke("grey");
	svg.arrow(screen(Point2(0.0, (*ys.start() - 1) as f32)), y_axis, ARROW_SIZE).stroke("grey");
	svg.text(x_axis + Vec2(8.0, 5.0), "x").fill("currentColor");
	svg.text(y_axis + Vec2(10.0, 8.0), "y").fill("currentColor");
	if *xs.start() == 1 && *ys.start() == 1 {
		svg.text(screen(Point2(0.0, 0.0)) + Vec2(-16.0, 18.0), "0").fill("currentColor").font_size(12.0);
	}
	for i in xs.filter(|&i| i != 0) {
		let tick = screen(Point2(i as f32, 0.0));
		svg.line(Line2(tick, tick + Vec2(0.0, 4.0))).stroke("grey");
		svg.text(tick + Vec2(-4.0, 18.0), &i.to_string()).fill("currentColor").font_size(12.0);
	}
	for i in ys.filter(|&i| i != 0) {
		let tick = screen(Point2(0.0, i as f32));
		svg.line(Line2(tick, tick - Vec2(4.0, 0.0))).stroke("grey");
		let x = if i < 0 { -23.0 } else { -16.0 };
		svg.text(tick + Vec2(x, 4.0), &i.to_string()).fill("currentColor").font_size(12.0);
	}
}

fn plane2() -> String {
	let plane = Plane2(Vec2(1.0, 8.0).norm(), 102.0);
	let origin = Point2(142.0, 27.0);
	let closest = origin + graph_vec(plane.project(Point2::ZERO));
	let normal = graph_vec(plane.normal);
	let along = normal.cw();
	let normal_base = closest + along * 196.0;
	let normal_tip = normal_base + normal * 38.0;

	let mut svg = SvgWriter::new(440.0, 214.0);
	let on_line = |x| closest + along * ((x - closest.x) / along.x);
	let left = on_line(12.0);
	let right = on_line(428.0);
	svg.polyline([left, right, Point2(right.x, 204.0), Point2(left.x, 204.0)]).fill("currentColor").fill_opacity(0.08);
	svg.line(Line2(left, right)).stroke("currentColor").stroke_width(1.5);
	svg.text(Point2(30.0, 81.0), "outside").fill("currentColor");
	svg.text(Point2(30.0, 171.0), "inside").fill("currentColor");

	svg.arrow(normal_base, normal_tip, 5.0).stroke("currentColor").stroke_width(1.5);
	svg.text(normal_tip + Vec2(9.0, 5.0), "normal").fill("currentColor");

	let corner = closest - along * 12.0;
	let up = normal * 12.0;
	svg.polyline([corner, corner + up, closest + up]).stroke("grey").fill("none");
	svg.arrow(origin, closest, 11.0).stroke("currentColor");
	svg.circle(Circle(origin, 3.0)).fill("currentColor");
	svg.circle(Circle(closest, 3.0)).fill("currentColor");
	svg.text(origin + Vec2(12.0, 5.0), "origin").fill("currentColor");
	svg.text((origin + closest) * 0.5 + Vec2(12.0, 5.0), "−normal * distance").fill("currentColor").font_size(14.0);
	svg.text(closest + Vec2(12.0, 33.0), "closest point").fill("currentColor");
	svg.close()
}

fn draw_guide(svg: &mut SvgWriter, color: &str, points: impl IntoIterator<Item = Point2<f32>>) {
	svg.polyline(points).fill("none").stroke(color).stroke_opacity(0.28).stroke_dasharray(&[4.0, 4.0]);
}

fn draw_plane(
	svg: &mut SvgWriter,
	screen: impl Fn(Point2<f32>) -> Point2<f32>,
	plane: Plane2<f32>,
	name: &str,
	pt: Point2<f32>,
	xs: std::ops::Range<f32>,
) {
	let along = plane.normal.cw();
	let at_x = |x| screen(pt + along * ((x - pt.x) / along.x));
	svg.line(Line2(at_x(xs.start), at_x(xs.end))).stroke("currentColor").stroke_width(1.5);

	let base = screen(pt);
	let normal = graph_vec(plane.normal);
	let up = normal * 7.0;
	let side = if normal.x < 0.0 { up.cw() } else { up.ccw() };
	svg.polyline([base + side, base + side + up, base + up]).stroke("grey").fill("none");
	let tip = screen(pt + plane.normal * 0.5);
	svg.arrow(base, tip, 5.0).stroke("currentColor").stroke_width(1.5);
	svg.text(tip + Vec2(-26.0, -5.0), name).fill("currentColor");
}

fn plane2_intersect_line() -> String {
	let pt = Point2(2.0, 5.0);
	let plane = Plane2::point(Vec2(1.0, 4.0).norm(), pt);
	let segment = Line2(Point2(3.0, 1.0), Point2(7.0, 5.0));
	let u = plane.intersect_line(segment).unwrap();
	let hit = segment.start + segment.delta() * u;
	let screen = |p| Point2(36.0, 250.0) + graph_vec(p) * 40.0;

	let mut svg = SvgWriter::new(440.0, 280.0);
	// The plane's defining point and the end of the segment share a horizontal guide.
	draw_guide(&mut svg, "currentColor", [screen(pt), screen(Point2(pt.x, 0.0))]);
	for (p, color) in [(segment.start, "currentColor"), (segment.end, "currentColor"), (hit, "red")] {
		draw_guide(&mut svg, color, [screen(Point2(0.0, p.y)), screen(p), screen(Point2(p.x, 0.0))]);
	}
	line2_axes(&mut svg, screen, 1..=8, 1..=5);
	draw_plane(&mut svg, screen, plane, "plane", pt, 0.0..9.0);
	svg.line(Line2(screen(segment.start), screen(hit))).stroke("red").stroke_width(2.0);
	svg.line(Line2(screen(hit), screen(segment.end))).stroke("currentColor").stroke_width(1.5);
	svg.circle(Circle(screen(segment.start), 2.5)).fill("currentColor");
	svg.circle(Circle(screen(segment.end), 2.5)).fill("currentColor");
	svg.circle(Circle(screen(hit), 4.0)).fill("red");
	svg.text(screen(hit) + Vec2(-21.0, -21.0), &format!("({hit:.0})")).fill("red").font_size(14.0);
	svg.text(screen(segment.start) + Vec2(9.0, 10.0), "start").fill("currentColor");
	svg.text(screen(segment.end) + Vec2(9.0, 5.0), "end").fill("currentColor");
	svg.text(screen((segment.start + hit) * 0.5) + Vec2(-54.0, -35.0), &format!("u = {u:.2}")).fill("red");
	svg.close()
}

fn line2_intersect() -> String {
	let line1 = Line2(Point2(0.0, 1.0), Point2(6.0, 4.0));
	let line2 = Line2(Point2(2.0, 4.0), Point2(8.0, 1.0));
	let result = line1.intersect(line2).unwrap();

	let screen = |p| Point2(36.0, 210.0) + graph_vec(p) * 40.0;

	let mut svg = SvgWriter::new(440.0, 240.0);
	// Each pair of endpoints shares a horizontal guide.
	draw_guide(&mut svg, "currentColor", [screen(line2.start), screen(Point2(line2.start.x, 0.0))]);
	for (p, color) in [(line1.end, "currentColor"), (line2.end, "currentColor"), (result, "red")] {
		draw_guide(&mut svg, color, [screen(Point2(0.0, p.y)), screen(p), screen(Point2(p.x, 0.0))]);
	}
	line2_axes(&mut svg, screen, 1..=8, 1..=4);
	for line in [line1, line2] {
		draw_segment(&mut svg, Line2(screen(line.start), screen(line.end)));
	}
	svg.circle(Circle(screen(result), 4.0)).fill("red");
	svg.text(screen(result) + Vec2(-21.0, -21.0), &format!("({result:.0})")).fill("red").font_size(14.0);
	svg.text(screen(line1.start) + Vec2(16.0, -48.0), "line1").fill("currentColor");
	svg.text(screen(line2.end) + Vec2(-64.0, -48.0), "line2").fill("currentColor");
	svg.close()
}

fn plane2_intersect() -> String {
	let pt1 = Point2(2.0, 2.0);
	let pt2 = Point2(6.0, 2.0);
	let plane1 = Plane2::point(Vec2(-1.0, 2.0).norm(), pt1);
	let plane2 = Plane2::point(Vec2(1.0, 2.0).norm(), pt2);
	let result = plane1.intersect(plane2).unwrap();
	let screen = |p| Point2(36.0, 250.0) + graph_vec(p) * 40.0;

	let mut svg = SvgWriter::new(440.0, 280.0);
	// Both planes are defined at the same height, so they share a horizontal guide.
	draw_guide(&mut svg, "currentColor", [screen(pt1), screen(Point2(pt1.x, 0.0))]);
	for (p, color) in [(pt2, "currentColor"), (result, "red")] {
		draw_guide(&mut svg, color, [screen(Point2(0.0, p.y)), screen(p), screen(Point2(p.x, 0.0))]);
	}
	line2_axes(&mut svg, screen, 1..=8, 1..=5);
	draw_plane(&mut svg, screen, plane1, "plane1", pt1, 0.0..9.0);
	draw_plane(&mut svg, screen, plane2, "plane2", pt2, 0.0..9.0);
	svg.circle(Circle(screen(result), 4.0)).fill("red");
	svg.text(screen(result) + Vec2(-21.0, -21.0), &format!("({result:.0})")).fill("red").font_size(14.0);
	svg.close()
}
