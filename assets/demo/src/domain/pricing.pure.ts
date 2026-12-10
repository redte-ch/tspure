export type Trip = { distanceKm: number; seats: number }

export const price = (trip: Trip): number => {
  let total = trip.distanceKm * 0.1
  return total / trip.seats
}

export const stamp = (): number => Date.now()
