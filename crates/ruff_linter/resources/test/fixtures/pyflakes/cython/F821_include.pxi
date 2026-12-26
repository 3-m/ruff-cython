# A `.pxi` is pasted into whichever file includes it, so it can use the names that file
# declares. A name used here may be defined by any includer, so F821 can never know that a
# name is undefined and is off for the whole file, in every kind of definition.
# not-applicable(cdef, cpdef, cdef class): the names a `.pxi` may use depend on the file that includes it.
cdef double scaled(double value):
    return value * SCALE


def describe():
    return Point(0, 0)


cpdef double offset(double value):
    return value + SCALE


cdef class Scaler:
    cdef double factor

    def apply(self, double value):
        return value * self.factor * SCALE
