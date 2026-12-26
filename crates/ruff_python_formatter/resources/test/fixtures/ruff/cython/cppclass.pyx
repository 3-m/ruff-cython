cdef extern from "<vector>" namespace "std" nogil:
    cdef cppclass vector[T, Alloc=*]:  # only the defaults are declarable here
        """The declaration file cannot repeat the real default argument."""

        vector()
        vector(size_t count)

        T &operator[](size_t index)
        bint operator==(const vector[T] &other)

        # A nested class carries no keyword of its own.
        cppclass iterator:
            T &operator*()
            iterator operator++()

        # Named before it is defined.
        cppclass const_iterator

        cppclass const_iterator:
            const T &operator*()


cdef extern from "registry.h":
    cdef cppclass Registry "reg_t"[K, V](Base, Counted) nogil:
        void insert(K key, V value)


cdef extern from "comma.h":
    cdef cppclass Cursor:
        # The `operator,` overload, which the tree stores verbatim.
        Cursor operator,(Cursor other)


cdef extern from "factory.hpp":
    cdef cppclass Factory:
        @staticmethod
        # A comment between a decorator and a prototype.
        int   create( int value )
