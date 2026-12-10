export type Seat = { taken: boolean }

export const free = (seats: Seat[]): Seat[] => seats.filter((seat) => !seat.taken)
