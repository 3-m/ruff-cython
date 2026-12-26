# A `property` block whose body is only `pass` is valid only on the header line: Cython rejects
# `pass` on its own line inside a property block.
cdef class Holder:
    cdef int value

    property empty: pass

    property commented: pass  # Trailing comment.

    property value_property:
        """The value."""

        def __get__(self):
            return self.value
