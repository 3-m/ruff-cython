# Test ISC003: explicit-string-concatenation
# The rule only fires on a `+`-concatenation that spans multiple lines inside
# parentheses; a single-line `"a" + "b"` is not its trigger.

# Should detect: multi-line concatenation within parens
z = (
    "The quick brown fox jumps over the lazy "  # ISC003
    + "dog"
)

# In cdef function
cdef void concat_strings():
    s = (
        "foo"  # ISC003
        + "bar"
    )

# In cpdef function
cpdef void concat_strings_cpdef():
    s = (
        "foo"  # ISC003
        + "bar"
    )

# In cdef class method
cdef class StringConcatenator:
    def concat_in_method(self):
        s = (
            "foo"  # ISC003
            + "bar"
        )

# Should NOT fire: single-line concatenation
y = "a" + "b" + "c"
