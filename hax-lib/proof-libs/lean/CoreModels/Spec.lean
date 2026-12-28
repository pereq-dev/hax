module
public import CoreModels.Spec.RustPrimitives.Arithmetic
public import CoreModels.Spec.RustPrimitives.Slice
public import CoreModels.Spec.Core.Num
public import CoreModels.Spec.Core.Array
public import CoreModels.Spec.Core.Clone
public import CoreModels.Spec.Core.Slice
public import CoreModels.Spec.Core.Convert
public import CoreModels.Spec.Core.Iter

@[expose] public section

/- `vcgen` does not unfold a trait method, i.e. a field of the structure that models the trait, unless
it is registered as a spec. These are the methods that contracts use most: `==`, calls of closures,
and conversions. For an abstract instance, specs from the context still apply. -/
attribute [spec]
  CoreModels.core.cmp.PartialEq.eq
  CoreModels.core.ops.function.Fn.call
  CoreModels.core.convert.Into.into
  CoreModels.core.convert.From.from
