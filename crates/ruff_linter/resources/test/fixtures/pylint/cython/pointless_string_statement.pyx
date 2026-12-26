"""Module docstring."""

cdef int counter = 0
"Pointless string after a C declaration."  # PLW0105


cdef int c_function(int value):
    """C function docstring."""
    "Pointless string in a C function body."  # PLW0105
    return value


cpdef int cp_function(int value):
    """C/Python function docstring."""
    "Pointless string in a cpdef function body."  # PLW0105
    return value


cdef class Extension:
    """Extension type docstring."""

    cdef public int size
    """Attribute docstring for a C field."""

    cdef readonly object left, right
    """Attribute docstring for a declaration of several C fields."""

    attribute = 1
    """Attribute docstring."""

    cdef void method(self):
        """Method docstring."""
        "Pointless string in a C method body."  # PLW0105


cdef void misplaced_docstring():
    cdef int value
    """Pointless string after a C local declaration."""  # PLW0105


cdef void loop(int n):
    """Docstring."""
    cdef int i
    for i from 0 <= i < n:
        "Pointless string in a for-from loop."  # PLW0105


# The first string of a legacy `property` block is the docstring of the property.
cdef class WithProperty:
    cdef int _x

    property x:
        """Property docstring."""

        def __get__(self):
            return self._x

    property y:
        def __get__(self):
            return self._x
        "Pointless string after a method of a property block."  # PLW0105


# The first string of a C++ class is its docstring.
cdef cppclass CppClass:
    """C++ class docstring."""
    int x


cdef extern from *:
    cdef cppclass ExternCppClass:
        """Extern C++ class docstring."""
        int area()
