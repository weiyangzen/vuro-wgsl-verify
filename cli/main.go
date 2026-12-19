// SPDX-License-Identifier: Apache-2.0
package main

import (
	"crypto/sha256"
	"encoding/binary"
	"encoding/hex"
	"fmt"
	"os"
	"sort"
	"strings"
	"time"
)

type MilestoneReceipt struct {
	MilestoneID string
	CommitSHA   string
	License     string
	PayloadSize int
	ClosedDep   bool
}

func ValidateReceipt(r MilestoneReceipt) uint32 {
	var m uint32
	if r.MilestoneID != "M1" && r.MilestoneID != "M2" && r.MilestoneID != "M3" {
		m |= 1
	}
	if len(r.CommitSHA) != 40 {
		m |= 2
	}
	if r.License != "MIT" && r.License != "Apache-2.0" && r.License != "MIT OR Apache-2.0" && r.License != "Apache-2.0 OR MIT" {
		m |= 4
	}
	if r.ClosedDep {
		m |= 8
	}
	if r.PayloadSize <= 0 || r.PayloadSize > 4096 {
		m |= 16
	}
	return m
}

func VerifyWasmHeader(raw []byte) error {
	if len(raw) < 8 || string(raw[:4]) != "\x00asm" {
		return fmt.Errorf("ERR_WASM_BAD_MAGIC")
	}
	if raw[4] != 1 || raw[5] != 0 || raw[6] != 0 || raw[7] != 0 {
		return fmt.Errorf("ERR_WASM_BAD_VERSION")
	}
	return nil
}

func main() {
	if len(os.Args) >= 3 && os.Args[1] == "check-wasm" {
		raw, err := os.ReadFile(os.Args[2])
		if err != nil {
			fmt.Fprintln(os.Stderr, err)
			os.Exit(1)
		}
		if err := VerifyWasmHeader(raw); err != nil {
			fmt.Fprintln(os.Stderr, err)
			os.Exit(1)
		}
		sum := sha256.Sum256(raw)
		fmt.Printf("{\"status\":\"ok\",\"bytes\":%d,\"sha256\":\"%s\"}\n", len(raw), hex.EncodeToString(sum[:])[:16])
		return
	}

	// Default: 3x 10,000 receipt deterministic throughput benchmark
	recs := make([]MilestoneReceipt, 10000)
	base := strings.Repeat("a", 36)
	ms := []string{"M1", "M2", "M3"}
	for i := 0; i < 10000; i++ {
		recs[i] = MilestoneReceipt{
			MilestoneID: ms[i%3],
			CommitSHA:   fmt.Sprintf("%s%04x", base, i),
			License:     "Apache-2.0",
			PayloadSize: 512 + (i % 3500),
			ClosedDep:   i%17 == 0,
		}
	}
	var digs [3]string
	minRps := 1e18
	maxP99 := 0.0
	for r := 0; r < 3; r++ {
		t0 := time.Now()
		h := sha256.New()
		var buf [4]byte
		ns := make([]float64, len(recs))
		for i, rec := range recs {
			s0 := time.Now()
			mask := ValidateReceipt(rec)
			binary.LittleEndian.PutUint32(buf[:], mask)
			h.Write(buf[:])
			ns[i] = float64(time.Since(s0).Nanoseconds())
		}
		dt := time.Since(t0).Seconds()
		if dt < 1e-9 {
			dt = 1e-9
		}
		rps := float64(len(recs)) / dt
		if rps < minRps {
			minRps = rps
		}
		sort.Float64s(ns)
		p99 := ns[9900] / 1e6
		if p99 > maxP99 {
			maxP99 = p99
		}
		digs[r] = hex.EncodeToString(h.Sum(nil))
	}
	if digs[0] != digs[1] || digs[1] != digs[2] {
		fmt.Fprintln(os.Stderr, "ERR: nondeterministic receipts")
		os.Exit(1)
	}
	fmt.Printf("{\"tool\":\"vuro-wgsl-cli-go\",\"records\":10000,\"runs\":3,\"sha256\":\"%s\",\"min_records_per_sec\":%.0f,\"p99_ms\":%.6f}\n",
		digs[0][:16], minRps, maxP99)
}
