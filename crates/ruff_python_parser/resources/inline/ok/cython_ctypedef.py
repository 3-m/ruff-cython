# parse_options: {"mode": "cython"}
ctypedef unsigned long ulong
ctypedef int (*callback)(void *, int) except -1 nogil
ctypedef public api double real_t
ctypedef int myint "my_int_t"
ctypedef double[:, ::1] matrix_view
