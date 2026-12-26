# parse_options: {"mode": "cython"}
cdef class Shape:
    property area:
        def __get__(self):
            return self._area
        def __set__(self, double value):
            self._area = value
    property name:
        """The shape's name."""
        def __get__(self):
            return self._name
