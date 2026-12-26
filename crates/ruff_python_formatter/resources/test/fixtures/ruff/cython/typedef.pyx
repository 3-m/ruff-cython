ctypedef int my_int
ctypedef unsigned long ulong_t
ctypedef const char *cstring

# A typedef may introduce several names at once.
ctypedef int small_t, also_small_t

# Function-pointer typedefs.
ctypedef int (*callback_t)(void *)
ctypedef int (*checked_t)(void *) except? -1 nogil

# Array and templated typedefs.
ctypedef int row_t[4]
ctypedef vector[int] int_vector

ctypedef np.float64_t DTYPE_t
