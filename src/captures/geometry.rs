use super::document::{Annotation, Point, Tool};

pub(super) enum Segment {
    Move(Point),
    Line(Point),
    Close,
}

pub(super) fn trace(annotation: &Annotation, mut append: impl FnMut(Segment)) {
    let points = &annotation.points;
    if points.len() < 2 {
        return;
    }
    let first = points[0];
    let last = points[points.len() - 1];
    append(Segment::Move(first));
    if annotation.tool == Tool::Rectangle {
        append(Segment::Line(Point::new(last.x, first.y)));
        append(Segment::Line(last));
        append(Segment::Line(Point::new(first.x, last.y)));
        append(Segment::Close);
        return;
    }
    for point in &points[1..] {
        append(Segment::Line(*point));
    }
    if annotation.tool == Tool::Arrow
        && let Some([left, tip, right]) = annotation.arrow_head()
    {
        append(Segment::Move(left));
        append(Segment::Line(tip));
        append(Segment::Line(right));
    }
}
