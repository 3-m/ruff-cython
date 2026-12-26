# FLY002: static-join-to-fstring

# Python baseline: bad
result = ", ".join(["a", "b", "c"])  # FLY002


# Python baseline: good (variable join)
def good_var_join():
    joiner = ", "
    return joiner.join(["a", "b", "c"])  # silent


# Python baseline: negative (set join, not list)
nok1 = "x".join({"4", "5", "yee"})  # silent


# cdef function: should fire
cdef str cdef_join_test():
    return "|".join(["x", "y", "z"])  # FLY002


# cpdef function: should fire
cpdef str cpdef_join_test():
    return "|".join(["x", "y", "z"])  # FLY002


# cdef class with method
cdef class MyStringFormatter:
    def method_def(self):
        items = ["one", "two", "three"]
        return " - ".join(items)

    cdef str cdef_method(self):
        return "-".join(["part1", "part2"])  # FLY002

    cpdef str cpdef_method(self):
        return ":".join(["a", "b", "c", "d"])  # FLY002
