//! Objects: where they fit, and their members.

use super::array::NO_WHOLE_ARRAY;
use super::tree::{ExpressionId, ExpressionKind, Place};
use super::vector::method_of;
use super::{Called, Checker, Found, NO_NUMBER};
use crate::array::ArrayFunction;
use crate::error::quoted;
use crate::parse::tree::{self as parsed, BinaryOperator, Name};
use crate::quaternion::QuatFunction;
use crate::resolve::{Function, Meaning, Member};
use crate::source::Span;
use crate::text::TextFunction;
use crate::types::{ClassId, Field, FunctionId, Type};

impl Checker<'_, '_> {
    /// Whether a value of one type can be used as another one without a cast.
    pub(super) fn fits(&self, found: Type, needed: Type) -> bool {
        match (found, needed) {
            // An object is true unless it is `null`, and a text unless it is empty,
            // and a name unless it is `'None'`.
            (
                Type::Object(_) | Type::Null | Type::Struct(_) | Type::String | Type::Name,
                Type::Bool,
            )
            | (Type::Null, Type::Object(_) | Type::Null | Type::Struct(_)) => true,
            (Type::Object(found), Type::Object(needed)) => {
                self.program.index.is_kind_of(found, needed)
            }
            (Type::Struct(found), Type::Struct(needed)) => found == needed,
            (Type::String | Type::Name, Type::String | Type::Name) => true,
            (Type::Struct(_) | Type::Array(_) | Type::String | Type::Name, _)
            | (_, Type::Struct(_) | Type::Array(_) | Type::String | Type::Name) => false,
            _ if found.is_vector() || needed.is_vector() => found == needed,
            _ => !found.is_object() && !needed.is_object(),
        }
    }

    /// Reports a value that does not fit, and tells whether it does.
    pub(super) fn expect(&mut self, id: ExpressionId, needed: Type) -> bool {
        if needed.is_whole() && self.becomes_character(id, needed) {
            return true;
        }
        let Some(expression) = self.checked.expressions.get(id.0) else {
            return false;
        };
        let (found, span) = (expression.result, expression.span);
        match found.filter(|it| !self.fits(*it, needed)) {
            Some(found) => {
                self.mismatch(span, found, needed);
                false
            }
            None => true,
        }
    }

    pub(super) fn mismatch(&mut self, span: Span, found: Type, needed: Type) {
        let (needed, found) = (self.described(needed), self.described(found));
        let message = format!("expected {needed}, found {found}");
        self.errors.report(span, message);
    }

    pub(super) fn described(&self, it: Type) -> String {
        match it {
            Type::Object(class) => {
                let name = self.program.index.class_name(class);
                format!("an object of the class {}", quoted(&name))
            }
            Type::Struct(id) => {
                let name = self.program.index.class_name(id);
                format!("the struct {}", quoted(&name))
            }
            Type::Array(id) => {
                let element = self.program.index.arrays.element(id);
                let name = match element.map(|it| (it.result, it.is_float)) {
                    Some((Type::Object(class), _)) => self.program.index.class_name(class),
                    Some((_, true)) => "float".into(),
                    Some((result, false)) => result.word().unwrap_or_default().into(),
                    None => "".into(),
                };
                format!("an {}", quoted(&format!("Array<{name}>")))
            }
            Type::Null => "`null`".to_owned(),
            Type::Int => "an `int`".to_owned(),
            _ => format!("a `{}`", it.word().unwrap_or_default()),
        }
    }

    /// Checks whether two values of which at least one is an object can be
    /// compared.
    pub(super) fn compared(
        &mut self,
        operator: BinaryOperator,
        left: ExpressionId,
        right: ExpressionId,
        span: Span,
    ) -> Option<(ExpressionKind, Type)> {
        let (first, second) = (self.type_of(left)?, self.type_of(right)?);
        if !matches!(operator, BinaryOperator::Equal | BinaryOperator::NotEqual) {
            self.errors.report(span, NO_NUMBER);
            return None;
        }
        let are_objects = [first, second]
            .iter()
            .all(|it| it.is_object() || matches!(it, Type::Struct(_)));
        if !are_objects || !self.fits(first, second) && !self.fits(second, first) {
            let (first, second) = (self.described(first), self.described(second));
            let message = format!("{first} cannot be compared with {second}");
            self.errors.report(span, message);
            return None;
        }
        Some((ExpressionKind::Binary(operator, left, right), Type::Bool))
    }

    /// The type of a `?:` if at least one of its values is an object or struct.
    // QUIRK(both-values-need-the-same-class): seen in UZDoom 5.0.4.
    pub(super) fn common(
        &mut self,
        then: ExpressionId,
        otherwise: ExpressionId,
        span: Span,
    ) -> Option<Type> {
        let (first, second) = (self.type_of(then)?, self.type_of(otherwise)?);
        match (first, second) {
            (_, Type::Null) if first.is_object() || matches!(first, Type::Struct(_)) => Some(first),
            (Type::Null, Type::Object(_) | Type::Struct(_)) => Some(second),
            _ if first == second => Some(first),
            _ => {
                let (first, second) = (self.described(first), self.described(second));
                let message = format!("`?:` cannot give either {first} or {second}");
                self.errors.report(span, message);
                None
            }
        }
    }

    /// An expression that has to be an object or `null`, with its type.
    pub(super) fn object(&mut self, id: ExpressionId) -> Option<Type> {
        let expression = self.checked.expressions.get(id.0)?;
        let (found, span) = (expression.result?, expression.span);
        if !found.is_object() {
            let message = format!("expected an object, found {}", self.described(found));
            self.errors.report(span, message);
            return None;
        }
        Some(found)
    }

    /// Checks a class that is called like a function, such as `Imp(monster)`.
    pub(super) fn cast_object(&mut self, id: ExpressionId, class: ClassId, span: Span) -> Found {
        let needed = Type::Object(class);
        let kind = self.object(id).map(|found| {
            // Nothing has to be asked while running if it always fits.
            if self.fits(found, needed) {
                ExpressionKind::Convert(id)
            } else {
                ExpressionKind::Cast(id, class)
            }
        });
        self.add_found(kind.map(|it| (it, needed)), span)
    }

    /// The object that the function belongs to.
    pub(super) fn own_object(&mut self, span: Span) -> Option<ExpressionId> {
        let result = self.locals.first().copied().flatten();
        match self.add(ExpressionKind::Local(0, 0), result, span) {
            Found::Value(object) => Some(object),
            _ => None,
        }
    }

    /// A field of an object, or of a struct that is a reference.
    pub(super) fn field(
        &mut self,
        object: Option<ExpressionId>,
        field: Field,
        span: Span,
    ) -> Found {
        let kind = object.zip(field.result);
        let kind = kind.map(|(object, result)| (ExpressionKind::Field(object, field), result));
        self.add_found(kind, span)
    }

    /// A field of the struct that an expression names. If the struct lies within
    /// an object or another struct, that is a field of those further on.
    fn inner_field(&mut self, holder: ExpressionId, inner: Field, span: Span) -> Found {
        if self.is_reference(holder) {
            return self.field(Some(holder), inner, span);
        }
        let expression = self.checked.expressions.get_mut(holder.0);
        let expression = expression.zip(inner.result);
        let Some((expression, result)) = expression else {
            return Found::Neither;
        };
        match &mut expression.kind {
            ExpressionKind::Field(_, field) | ExpressionKind::Part(_, field) => {
                *field = Field {
                    // Objects with too many fields have been reported.
                    index: field.index.saturating_add(inner.index),
                    ..inner
                };
            }
            ExpressionKind::Local(local, _) => {
                expression.kind = ExpressionKind::Part(*local, inner);
            }
            _ => {}
        }
        expression.result = Some(result);
        expression.span = span;
        Found::Value(holder)
    }

    /// Reports a function that the class of the script cannot use, and tells
    /// whether it can.
    fn can_use(&mut self, function: &Function<'_>, span: Span) -> bool {
        let (access, owner, name) = (function.access, function.class, function.name.text);
        let refusal = (self.program.index).refusal(access, owner, name, self.class);
        let can_use = refusal.is_none();
        refusal
            .into_iter()
            .for_each(|it| self.errors.report(span, it));
        can_use
    }

    /// A function that a call names without an object, or through `super`.
    pub(super) fn function(
        &mut self,
        id: FunctionId,
        kind: &parsed::ExpressionKind<'_>,
        span: Span,
    ) -> Found {
        let Some(function) = self.program.functions.get(id.index()) else {
            return Found::Neither;
        };
        if !self.can_use(function, span) {
            return Found::Neither;
        }
        let mut called = Called {
            function: id,
            object: None,
            is_virtual: false,
        };
        if !function.is_method {
            return Found::Function(called);
        }
        let has_class = matches!(kind, parsed::ExpressionKind::Member(class, _)
            if matches!(self.body.meanings.get(class.0), Some(Meaning::Class(_))));
        if has_class || !self.is_method {
            let name = quoted(function.name.text);
            let message = format!("{name} needs an object, as it is not `static`");
            self.errors.report(span, message);
            return Found::Neither;
        }
        // Through `super`, it is always the one of the parent.
        called.is_virtual =
            matches!(kind, parsed::ExpressionKind::Name(_)) && function.slot.is_some();
        if function.is_abstract() && !called.is_virtual {
            let name = quoted(function.name.text);
            let message = format!("{name} is `abstract`, so the parent has nothing to run");
            self.errors.report(span, message);
            return Found::Neither;
        }
        called.object = self.own_object(span);
        Found::Function(called)
    }

    /// A function that a call names behind an object.
    pub(super) fn method(&mut self, object: parsed::ExpressionId, name: Name<'_>) -> Found {
        let object = self.owner(object);
        let Some((object, found)) = object.and_then(|it| Some((it, self.type_of(it)?))) else {
            return Found::Neither;
        };
        if let Some(method) = method_of(found, name.text) {
            return Found::VectorMethod(method, object);
        }
        if let (Type::Quat, Some(function)) = (found, QuatFunction::find(name.text)) {
            // QUIRK(an-object-before-a-constant-is-ignored): also a `Quat`. Seen in
            // UZDoom 5.0.4.
            let first = self.checked.start(object);
            self.checked.expressions.truncate(first.0);
            return Found::QuatFunction(function);
        }
        if let (Type::String, Some(function)) = (found, TextFunction::find(name.text)) {
            if function.is_static() {
                // QUIRK(an-object-before-a-constant-is-ignored): also a text before
                // such a function. Seen in UZDoom 5.0.4.
                let first = self.checked.start(object);
                self.checked.expressions.truncate(first.0);
                return Found::TextFunction(function, None);
            }
            return Found::TextFunction(function, Some(object));
        }
        if let (Type::Array(_), Some(function)) = (found, ArrayFunction::find(name.text)) {
            return Found::ArrayFunction(function, object);
        }
        let member = match found {
            Type::Object(class) | Type::Struct(class) => {
                self.program.index.member_named(class, name.text)
            }
            _ => None,
        };
        let Some(Member::Function(id)) = member else {
            let (found, name_text) = (self.described(found), quoted(name.text));
            let message = format!("{found} has no function {name_text}");
            self.errors.report(name.span, message);
            return Found::Neither;
        };
        let function = self.program.functions.get(id.index());
        if !function.is_some_and(|it| self.can_use(it, name.span)) {
            return Found::Neither;
        }
        if matches!(found, Type::Struct(_)) {
            self.refer(object);
        }
        let mut called = Called {
            function: id,
            object: Some(object),
            is_virtual: function.is_some_and(|it| it.slot.is_some()),
        };
        if function.is_some_and(|it| it.is_method) {
            return Found::Function(called);
        }
        // QUIRK(an-object-before-a-constant-is-ignored): also before a `static`
        // function. Seen in UZDoom 5.0.4.
        let first = self.checked.start(object);
        self.checked.expressions.truncate(first.0);
        called.object = None;
        Found::Function(called)
    }

    /// A name behind an object.
    pub(super) fn member(
        &mut self,
        object: parsed::ExpressionId,
        name: Name<'_>,
        span: Span,
    ) -> Found {
        let Some(object) = self.owner(object) else {
            return Found::Neither;
        };
        let Some(found) = self.type_of(object) else {
            return Found::Neither;
        };
        if found.is_vector() {
            return self.vector_part(object, found, name, span);
        }
        let text = quoted(name.text);
        let (Type::Object(class) | Type::Struct(class)) = found else {
            return self.no_member(found, name);
        };
        let message = match self.program.index.member_named(class, name.text) {
            Some(Member::Field(field)) => {
                match (self.program.index).field_refusal(class, name.text, self.class) {
                    None if matches!(found, Type::Struct(_)) => {
                        return self.inner_field(object, field, span);
                    }
                    None => return self.field(Some(object), field, span),
                    Some(refusal) => refusal,
                }
            }
            Some(Member::Constant(constant)) => {
                // QUIRK(an-object-before-a-constant-is-ignored): not even a call
                // that gives it runs. Seen in UZDoom 5.0.4.
                let first = self.checked.start(object);
                self.checked.expressions.truncate(first.0);
                return self.named_constant(constant, span);
            }
            Some(Member::Function(_)) => format!("{text} is a function, not a value"),
            Some(Member::Enumeration | Member::Struct(_)) | None => {
                format!("{} has no member {text}", self.described(found))
            }
        };
        self.errors.report(name.span, message);
        Found::Neither
    }

    pub(super) fn no_member(&mut self, found: Type, name: Name<'_>) -> Found {
        let (found, text) = (self.described(found), quoted(name.text));
        self.errors
            .report(name.span, format!("{found} has no member {text}"));
        Found::Neither
    }

    /// The variable or field that an expression changes, and its type.
    pub(super) fn target(&mut self, id: parsed::ExpressionId) -> Option<(Place, Type)> {
        let found = self.settable(id)?;
        if matches!(found.1, Type::Struct(_)) {
            let message = "a struct cannot be set as a whole, only its fields";
            self.errors.report(self.span(id), message);
            return None;
        }
        if matches!(found.1, Type::Array(_)) {
            self.errors.report(self.span(id), NO_WHOLE_ARRAY);
            return None;
        }
        Some(found)
    }

    /// The same for what an expression sets to a value. That can be a variable for
    /// the place of a struct, which then has the place of another one.
    // QUIRK(a-passed-struct-can-become-another-one): seen in UZDoom 5.0.4.
    pub(super) fn new_target(&mut self, id: parsed::ExpressionId) -> Option<(Place, Type)> {
        if let Some(&Meaning::Local(local)) = self.body.meanings.get(id.0)
            && matches!(self.locals.get(local), Some(Some(Type::Struct(_))))
            && self.refers(local)
        {
            return self.settable(id);
        }
        self.target(id)
    }

    /// Whether a variable is an `out` parameter, but not a struct. Those are
    /// alike with and without the word.
    pub(super) fn is_out(&self, local: usize) -> bool {
        let parameter = self.parameters.get(local);
        parameter.is_some_and(|it| it.is_out && !matches!(it.needed, Type::Struct(_)))
    }

    /// Whether a variable whose type is a struct has only the place of one: a
    /// parameter, or one declared with `let`.
    fn refers(&self, local: usize) -> bool {
        let structs = &self.checked.structs;
        structs.binary_search_by_key(&local, |it| it.0).is_err()
    }

    /// Whether an expression gives the place of a struct, as a parameter does or a
    /// call. Unlike other structs, it can be `null`, compared and returned.
    // QUIRK(only-a-passed-struct-can-be-null): seen in UZDoom 5.0.4.
    pub(super) fn is_reference(&self, id: ExpressionId) -> bool {
        let expression = self.checked.expressions.get(id.0);
        expression.is_some_and(|it| {
            matches!(it.result, Some(Type::Struct(_)))
                && match it.kind {
                    ExpressionKind::Local(local, _) => self.refers(local),
                    ExpressionKind::Field(..) | ExpressionKind::Part(..) => false,
                    _ => true,
                }
        })
    }

    /// Lets an expression that is a struct give the place of it.
    fn refer(&mut self, id: ExpressionId) {
        if !self.is_reference(id) {
            self.becomes_place(id);
        }
    }

    /// Lets a text in a field give its place, if something behind it can change it.
    // QUIRK(variables-are-read-late): and so is the text of a function. Seen in
    // UZDoom 5.0.4.
    pub(super) fn read_late(&mut self, text: ExpressionId) {
        let behind = self.checked.expressions.get(text.0 + 1..);
        let can_change = behind.unwrap_or_default().iter().any(|it| {
            matches!(
                it.kind,
                ExpressionKind::Call(..)
                    | ExpressionKind::CallVirtual(..)
                    | ExpressionKind::Assign(..)
            )
        });
        if can_change
            && let Some(expression) = self.checked.expressions.get(text.0)
            && !matches!(expression.kind, ExpressionKind::Local(..))
        {
            self.becomes_place(text);
        }
    }

    /// Lets a variable or field give its place. Tells whether the expression is one.
    pub(super) fn becomes_place(&mut self, id: ExpressionId) -> bool {
        let expression = self.checked.expressions.get_mut(id.0);
        let place = expression.and_then(|it| {
            (it.kind, _) = place_of(&it.kind, it.result)?;
            Some(())
        });
        place.is_some()
    }

    /// Two values that are compared. A struct can be, if at least one side is a
    /// reference.
    pub(super) fn both_compared(
        &mut self,
        left: parsed::ExpressionId,
        right: parsed::ExpressionId,
    ) -> Option<(ExpressionId, ExpressionId)> {
        let (first, second) = (self.found(left), self.found(right));
        if let (Found::Value(first), Found::Value(second)) = (first, second)
            && (self.is_reference(first) || self.is_reference(second))
            && self.type_of(first) == self.type_of(second)
        {
            self.refer(first);
            self.refer(second);
            return Some((first, second));
        }
        self.both(left, right)
    }

    /// The argument for an `out` parameter or a struct: a variable or field whose
    /// place the function gets, or `null`.
    pub(super) fn reference(
        &mut self,
        id: parsed::ExpressionId,
        needed: Type,
    ) -> Option<ExpressionId> {
        let is_struct = matches!(needed, Type::Struct(_));
        let argument = if is_struct {
            self.owner(id)?
        } else {
            self.value(id)?
        };
        let expression = self.checked.expressions.get_mut(argument.0)?;
        let (found, span) = (expression.result?, expression.span);
        if matches!(expression.kind, ExpressionKind::Null) {
            // QUIRK(null-as-an-out-argument): seen in UZDoom 5.0.4.
            return Some(argument);
        }
        if is_struct {
            if found != needed {
                self.mismatch(span, found, needed);
                return None;
            }
            self.refer(argument);
            return Some(argument);
        }
        if self.is_method && matches!(expression.kind, ExpressionKind::Local(0, _)) {
            let message = "`self` is always the object that the function belongs to";
            self.errors.report(span, message);
            return None;
        }
        let Some((kind, is_float)) = place_of(&expression.kind, expression.result) else {
            let message = "an `out` parameter needs a variable or field";
            self.errors.report(span, message);
            return None;
        };
        if found != needed {
            let (needed, found) = (self.described(needed), self.described(found));
            let message = format!("an `out` parameter needs exactly {needed}, found {found}");
            self.errors.report(span, message);
            return None;
        }
        if is_float {
            // QUIRK(a-float-field-cannot-be-out): seen in UZDoom 5.0.4.
            let message = "a `float` field cannot be an `out` argument, only a `double` can";
            self.errors.report(span, message);
            return None;
        }
        expression.kind = kind;
        Some(argument)
    }

    fn settable(&mut self, id: parsed::ExpressionId) -> Option<(Place, Type)> {
        let (mut variable, expressions) = (id, &self.body.tree.expressions);
        // QUIRK(a-step-before-a-variable-is-the-variable): so `++x = 5` sets it,
        // while `x++ = 5` is an error. Seen in UZDoom 5.0.4.
        while let Some(&parsed::ExpressionKind::Step(step, inner)) =
            expressions.get(variable.0).map(|it| &it.kind)
            && step.is_before
        {
            variable = inner;
        }
        let variable_kind = expressions.get(variable.0).map(|it| &it.kind);
        let is_element = matches!(variable_kind, Some(parsed::ExpressionKind::Index(..)));
        let meaning = self.body.meanings.get(variable.0);
        let is_out = matches!(meaning, Some(&Meaning::Local(local)) if self.is_out(local));
        if let Some(&Meaning::Local(local)) = meaning
            && !is_out
        {
            if local == 0 && self.is_method {
                let message = "`self` is always the object that the function belongs to";
                self.errors.report(self.span(id), message);
                return None;
            }
            // It is missing if its declaration has an error.
            let result = self.locals.get(local).copied().flatten();
            return result.map(|result| (Place::Local(local, 0), result));
        }
        let is_field = matches!(meaning, Some(Meaning::Member | Meaning::Field(_)));
        if (is_out || is_field || is_element)
            && let Found::Value(named) = self.found(id)
            && let Some(expression) = self.checked.expressions.get(named.0)
        {
            let place = match expression.kind {
                ExpressionKind::Local(local, offset)
                | ExpressionKind::Step(Place::Local(local, offset), _) => {
                    Some(Place::Local(local, offset))
                }
                ExpressionKind::Field(object, field)
                | ExpressionKind::Step(Place::Field { object, field, .. }, _) => {
                    Some(Place::Field {
                        object,
                        field,
                        named,
                    })
                }
                ExpressionKind::Part(local, field)
                | ExpressionKind::Step(Place::Part { local, field, .. }, _) => Some(Place::Part {
                    local,
                    field,
                    named,
                }),
                // A constant.
                _ => None,
            };
            if let Some(place) = place {
                return expression.result.map(|result| (place, result));
            }
        }
        if !matches!(self.found(id), Found::Neither) {
            let message = "only a variable can be set to a value";
            self.errors.report(self.span(id), message);
        }
        None
    }

    /// Leaves out reading a field whose old value does not matter, so that only
    /// its object is found. Gives the expression that does this.
    pub(super) fn only_owner(&mut self, place: Place) -> Option<ExpressionId> {
        let named = match place {
            Place::Local(..) => return None,
            Place::Field { named, .. } => named,
            Place::Part { local, named, .. } => {
                let expression = self.checked.expressions.get_mut(named.0)?;
                if matches!(expression.kind, ExpressionKind::Part(..)) {
                    expression.kind = ExpressionKind::Local(local, 0);
                }
                return None;
            }
        };
        let mut next = Some(named);
        while let Some(expression) = next.and_then(|it| self.checked.expressions.get_mut(it.0)) {
            let (object, inner) = match expression.kind {
                ExpressionKind::Step(Place::Field { object, named, .. }, _) => {
                    (object, Some(named))
                }
                ExpressionKind::Field(object, _) => (object, None),
                _ => break,
            };
            expression.kind = ExpressionKind::Owner(object);
            next = inner;
        }
        Some(named)
    }
}

/// The expression for the place of a variable or field, and whether that is a
/// `float`. Nothing else has a place.
fn place_of(kind: &ExpressionKind, result: Option<Type>) -> Option<(ExpressionKind, bool)> {
    Some(match *kind {
        ExpressionKind::Local(it, offset) => {
            let field = Field {
                index: offset.into(),
                ..Field::whole(result?)
            };
            (ExpressionKind::PlaceOf(it, field), false)
        }
        ExpressionKind::Part(it, field) => (ExpressionKind::PlaceOf(it, field), field.is_float),
        ExpressionKind::Field(object, field) => {
            (ExpressionKind::PlaceOfField(object, field), field.is_float)
        }
        _ => return None,
    })
}
