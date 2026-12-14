package main

import (
	"fmt"

	sampling "ricemath.com/sampling"
)

type source struct{ state uint64 }

func (r *source) NextU64() uint64 {
	r.state += 0x9e3779b97f4a7c15
	z := r.state
	z = (z ^ (z >> 30)) * 0xbf58476d1ce4e5b9
	z = (z ^ (z >> 27)) * 0x94d049bb133111eb
	return z ^ (z >> 31)
}

func exampleAa() {
fmt.Printf("%.6g\n", sampling.UniformOpen[float64](1<<63))
}

func exampleAb() {
rng := &source{state: 1}
fmt.Printf("%.6g\n", sampling.UniformFine[float64](rng))
}

func exampleAc() {
rng := &source{state: 1}
value, err := sampling.UniformBelow(6, rng)
if err != nil {
	panic(err)
}
fmt.Printf("%d\n", value)
}

func exampleAd() {
rng := &source{state: 1}
items := []int{1, 2, 3, 4, 5}
if err := sampling.Shuffle(items, rng); err != nil {
	panic(err)
}
fmt.Println(items)
}

func exampleAe() {
rng := &source{state: 1}
value, err := sampling.Exponential(2.0, rng)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", value)
}

func exampleAf() {
rng := &source{state: 1}
value, err := sampling.Weibull(1.5, 10.0, rng)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", value)
}

func exampleAg() {
rng := &source{state: 1}
value, err := sampling.Gumbel(0.0, 1.0, rng)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", value)
}

func exampleAh() {
rng := &source{state: 1}
value, err := sampling.Logistic(0.0, 1.0, rng)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", value)
}

func exampleAi() {
rng := &source{state: 1}
value, err := sampling.Cauchy(0.0, 1.0, rng)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", value)
}

func exampleAj() {
rng := &source{state: 1}
value, err := sampling.Pareto(3.0, 2.0, rng)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", value)
}

func exampleAk() {
rng := &source{state: 1}
value, err := sampling.StandardNormal[float64](rng)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", value)
}

func exampleAl() {
rng := &source{state: 1}
value, err := sampling.Normal(10.0, 2.0, rng)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", value)
}

func exampleAm() {
rng := &source{state: 1}
value, err := sampling.NormalTail(3.0, rng)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", value)
}

func exampleAn() {
rng := &source{state: 1}
value, err := sampling.Gamma(2.0, 3.0, rng)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", value)
}

func exampleAo() {
rng := &source{state: 1}
value, err := sampling.Beta(2.0, 5.0, rng)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", value)
}

func exampleAp() {
rng := &source{state: 1}
value, err := sampling.ChiSquared(4.0, rng)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", value)
}

func exampleAq() {
rng := &source{state: 1}
value, err := sampling.StudentT(5.0, rng)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", value)
}

func exampleAr() {
rng := &source{state: 1}
value, err := sampling.Bernoulli(0.25, rng)
if err != nil {
	panic(err)
}
fmt.Printf("%t\n", value)
}

func exampleAs() {
rng := &source{state: 1}
value, err := sampling.BernoulliRatio(1, 4, rng)
if err != nil {
	panic(err)
}
fmt.Printf("%t\n", value)
}

func exampleAt() {
rng := &source{state: 1}
value, err := sampling.Geometric(0.2, rng)
if err != nil {
	panic(err)
}
fmt.Printf("%d\n", value)
}

func exampleAu() {
weights := []uint64{3, 1, 2}
threshold := make([]uint64, len(weights))
alias := make([]uint32, len(weights))
work := make([]uint32, len(weights))
total, err := sampling.AliasBuild(weights, threshold, alias, work)
if err != nil {
	panic(err)
}
fmt.Println(total, threshold, alias)
}

func exampleAv() {
rng := &source{state: 1}
weights := []uint64{3, 1, 2}
threshold := make([]uint64, len(weights))
alias := make([]uint32, len(weights))
work := make([]uint32, len(weights))
total, err := sampling.AliasBuild(weights, threshold, alias, work)
if err != nil {
	panic(err)
}
index, err := sampling.AliasSample(threshold, alias, total, rng)
if err != nil {
	panic(err)
}
fmt.Println(index)
}

func exampleAw() {
rng := &source{state: 1}
out := make([]uint64, 4)
if err := sampling.ChooseSorted(10, out, rng); err != nil {
	panic(err)
}
fmt.Println(out)
}

func exampleAx() {
rng := &source{state: 1}
items := make([]uint64, 3)
var seen uint64
for item := uint64(1); item <= 10; item++ {
	if err := sampling.ReservoirOffer(items, &seen, item, rng); err != nil {
		panic(err)
	}
}
fmt.Println(items, seen)
}

func exampleAy() {
rng := &source{state: 1}
items := make([]uint64, 3)
keys := make([]float64, 3)
length := 0
for item := uint64(1); item <= 5; item++ {
	if err := sampling.WeightedReservoirOffer(items, keys, &length, item, float64(item), rng); err != nil {
		panic(err)
	}
}
fmt.Println(items, length)
}

func exampleAz() {
rng := &source{state: 1}
out := make([]float64, 4)
if err := sampling.Stratified(out, rng); err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", out)
}

func exampleBa() {
rng := &source{state: 1}
out := make([]float64, 6)
perm := make([]uint32, 3)
if err := sampling.LatinHypercube(3, out, perm, rng); err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", out)
}

func main() {
	exampleAa()
	fmt.Println("=====")
	exampleAb()
	fmt.Println("=====")
	exampleAc()
	fmt.Println("=====")
	exampleAd()
	fmt.Println("=====")
	exampleAe()
	fmt.Println("=====")
	exampleAf()
	fmt.Println("=====")
	exampleAg()
	fmt.Println("=====")
	exampleAh()
	fmt.Println("=====")
	exampleAi()
	fmt.Println("=====")
	exampleAj()
	fmt.Println("=====")
	exampleAk()
	fmt.Println("=====")
	exampleAl()
	fmt.Println("=====")
	exampleAm()
	fmt.Println("=====")
	exampleAn()
	fmt.Println("=====")
	exampleAo()
	fmt.Println("=====")
	exampleAp()
	fmt.Println("=====")
	exampleAq()
	fmt.Println("=====")
	exampleAr()
	fmt.Println("=====")
	exampleAs()
	fmt.Println("=====")
	exampleAt()
	fmt.Println("=====")
	exampleAu()
	fmt.Println("=====")
	exampleAv()
	fmt.Println("=====")
	exampleAw()
	fmt.Println("=====")
	exampleAx()
	fmt.Println("=====")
	exampleAy()
	fmt.Println("=====")
	exampleAz()
	fmt.Println("=====")
	exampleBa()
	fmt.Println("=====")
}
