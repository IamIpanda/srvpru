// SRVPRO_PLUGIN_NAME srvpro_api::plugin::roomlist
import { type ComponentType } from 'preact'
import { Suspense, lazy } from 'preact/compat'
import { useEffect, useState } from 'preact/hooks'
import { ReloadOutlined } from '@ant-design/icons'
import { Button, Space, Tooltip } from 'antd'
import type { PortalRoomAction } from '@srvpro/portal-sdk'

export type PlayerStatus = {
  score: number
  lp: number
  cards?: number | null
}

export type RoomPlayer = {
  id: string
  name: string
  ip?: string | null
  status?: PlayerStatus | null
  pos: number
}

export type Room = {
  roomid?: string | null
  roomname: string
  roommode?: number | null
  needpass: string
  users: RoomPlayer[]
  istart: string
  start_time?: number | null
}

export type RoomEvent =
  | { event: 'init'; data: Room[] }
  | { event: 'create'; data: Room }
  | { event: 'update'; data: Room }
  | { event: 'delete'; data: { name: string; started: boolean } }

const RETRY_DELAY = 2000
const refresh_handlers = new Set<() => void>()
let room_actions: Promise<PortalRoomAction[]> | undefined
const room_action_components = new Map<string, ComponentType<{ room: string }>>()

export function on_refresh(handler: () => void): () => void {
  refresh_handlers.add(handler)
  return () => { refresh_handlers.delete(handler) }
}

function read_room_actions(): Promise<PortalRoomAction[]> {
  room_actions ??= fetch('/api/rooms/actions').then((response) => response.ok ? response.json() as Promise<PortalRoomAction[]> : [])
  return room_actions
}

function room_action_component(plugin: string, name: string): ComponentType<{ room: string }> {
  const key = `${plugin}:${name}`
  const cached = room_action_components.get(key)
  if (cached !== undefined) return cached
  const component = lazy(async () => {
    const module = await import(/* @vite-ignore */ `/${plugin}.js`) as Record<string, ComponentType<{ room: string }>>
    const exported = module[name]
    if (exported === undefined) throw new Error(`${plugin} 没有导出 ${name}`)
    return { default: exported }
  })
  room_action_components.set(key, component)
  return component
}

export function apply_room_event(rooms: Room[], event: RoomEvent): Room[] {
  if (event.event === 'init') return event.data
  if (event.event === 'delete') return rooms.filter((room) => room.roomname !== event.data.name)
  const room = event.data
  if (!rooms.some((current) => current.roomname === room.roomname)) return [...rooms, room]
  return rooms.map((current) => (current.roomname === room.roomname ? room : current))
}

export function watch_rooms(on_event: (event: RoomEvent) => void): () => void {
  let socket: WebSocket | undefined
  let retry: number | undefined
  let stopped = false

  const open = () => {
    const credential = localStorage.getItem('srvpro_token')
    const query = credential === null ? '' : `?pass=${encodeURIComponent(credential)}`
    const protocol = location.protocol === 'https:' ? 'wss:' : 'ws:'
    socket = new WebSocket(`${protocol}//${location.host}/api/rooms/subscribe${query}`)
    socket.onmessage = (message) => on_event(JSON.parse(message.data as string) as RoomEvent)
    socket.onclose = () => { if (!stopped) retry = window.setTimeout(open, RETRY_DELAY) }
  }

  open()

  return () => {
    stopped = true
    window.clearTimeout(retry)
    socket?.close()
  }
}

export function RoomActions({ room }: { room: string }) {
  const [actions, set_actions] = useState<PortalRoomAction[]>([])

  useEffect(() => { read_room_actions().then(set_actions).catch(() => set_actions([])) }, [])

  if (actions.length === 0) return null
  return (
    <Space size={4}>
      {actions.map((action) => {
        const Component = room_action_component(action.plugin, action.export)
        return <Suspense key={action.plugin} fallback={null}><Component room={room} /></Suspense>
      })}
    </Space>
  )
}

export function Refresh() {
  return <Tooltip title="刷新"><Button type="text" icon={<ReloadOutlined />} onClick={() => { for (const handler of refresh_handlers) handler() }} /></Tooltip>
}

