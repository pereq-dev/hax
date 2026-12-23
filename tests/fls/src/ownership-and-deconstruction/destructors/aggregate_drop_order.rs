//! @fls: fls_kdqng6eovxns, fls_jzancf72i95f, fls_sup43es8ps8r, fls_tw36n3g32a0y
//! @title: The fields of a tuple and a struct and the elements of an array drop in order
//! @feature: drop
//! @lean(tier): unsupported
//! @lean(stage): extracted
//! @lean(reason): The ownership model and the value-model boundary of the input-language reference: a destructor whose body has an observable effect has no faithful reading, and the `Cell` that records the order is interior mutability. charon and aeneas accept the crate, and only the missing model of `Cell` stops it at `lake build` (`Unknown identifier core.cell.Cell`).
//! @fstar(tier): unsupported
//! @fstar(stage): extracted
//! @fstar(reason): the F* library of hax has no module `Core_models.Cell` (`Module name Core_models.Cell could not be resolved`); the outside-the-value-model section of the input-language reference.
//! @proverif(tier): unsupported
//! @proverif(stage): parsed
//! @proverif(reason): ProVerif parses the extraction only because it declares the missing model abstractly in `missingdecl.pvl`, and finds a trace on which the guard does not return `true` (`RESULT not event(GuardFailed) is false`); the outside-the-value-model section of the input-language reference.

use core::cell::Cell;

pub struct Logger<'a> {
    pub log: &'a Cell<u32>,
    pub tag: u32,
}

impl Drop for Logger<'_> {
    fn drop(&mut self) {
        self.log.set(self.log.get() * 10 + self.tag);
    }
}

pub fn tuple_order() -> u32 {
    let log = Cell::new(0);
    {
        let _pair = (Logger { log: &log, tag: 1 }, Logger { log: &log, tag: 2 });
    }
    log.get()
}

pub struct Pair<'a> {
    pub first: Logger<'a>,
    pub second: Logger<'a>,
}

pub fn struct_order() -> u32 {
    let log = Cell::new(0);
    {
        let _pair = Pair {
            first: Logger { log: &log, tag: 1 },
            second: Logger { log: &log, tag: 2 },
        };
    }
    log.get()
}

pub fn array_order() -> u32 {
    let log = Cell::new(0);
    {
        let _all = [
            Logger { log: &log, tag: 1 },
            Logger { log: &log, tag: 2 },
            Logger { log: &log, tag: 3 },
        ];
    }
    log.get()
}

#[hax_test::equiv]
pub fn drops_in_order() -> bool {
    tuple_order() == 12 && struct_order() == 12 && array_order() == 123
}
