import numpy as np  # I001
import alpha as a
cimport beta as b  # I001
from gamma cimport LongName as L, Short


cdef void cdef_f():
    import numpy as np  # I001
    import alpha as a


cpdef void cpdef_f():
    from gamma import LongName as L, Short  # I001


cdef class Aliases:
    cdef void cdef_method(self):
        import numpy as np  # I001
        import alpha as a
