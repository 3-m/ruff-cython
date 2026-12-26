import alpha as a
import numpy as np  # I001

cimport beta as b  # I001
from gamma cimport LongName as L
from gamma cimport Short


cdef void cdef_f():
    import alpha as a
    import numpy as np  # I001


cpdef void cpdef_f():
    from gamma import LongName as L  # I001
    from gamma import Short


cdef class Aliases:
    cdef void cdef_method(self):
        import alpha as a
        import numpy as np  # I001
