# parse_options: {"mode": "cython"}
cdef extern from "<vector>" namespace "std" nogil:
    cdef cppclass vector[T, Alloc=*]:
        """A docstring, which Cython discards."""
        ctypedef T value_type
        ctypedef size_t size_type
        vector() except +
        T& operator[](size_type)
        bint operator==(const vector&, const vector&)
        void push_back(T&)
        size_type max_size() const
        cppclass const_iterator
        cppclass iterator:
            T& operator*()
            iterator operator++()
    cdef cppclass Derived[T](vector[T]) nogil:
        pass
    cdef cppclass Forward
    cdef cppclass numeric_limits[T]:
        const bint is_specialized
        @staticmethod
        T min()
        @cython.something(1)
        T max()
    cdef cppclass unique_ptr[T]:
        T* operator->()
        bint operator!()
        bint operator bool()
        void destroy[U](U *)
