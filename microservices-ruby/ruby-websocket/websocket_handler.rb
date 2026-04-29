require 'faye/websocket'
require 'json'

class WebSocketHandler
  class << self
    def handle(ws, logger)
      @connections ||= []
      @connections << ws
      logger.info "WebSocket connected (total: #{@connections.size})"

      ws.on :open do
        send_message(ws, { type: 'connected', message: 'Welcome to chat' })
      end

      ws.on :message do |event|
        begin
          data = JSON.parse(event.data)
          handle_message(ws, data, logger)
        rescue JSON::ParserError => e
          send_error(ws, "Invalid JSON: #{e.message}")
        end
      end

      ws.on :close do
        @connections.delete(ws)
        logger.info "WebSocket disconnected (total: #{@connections.size})"
      end

      ws.on :error do |error|
        logger.error "WebSocket error: #{error.message}"
      end
    end

    def connection_count
      @connections&.size || 0
    end

    def broadcast(message, exclude = nil)
      return unless @connections
      @connections.each do |ws|
        next if ws == exclude
        send_message(ws, message)
      end
    end

    private

    def handle_message(ws, data, logger)
      type = data['type']

      case type
      when 'join'
        room_name = data['room']
        unless room_name
          send_error(ws, 'room name required')
          return
        end

        room = Room.find(room_name)
        unless room
          send_error(ws, "Room '#{room_name}' not found")
          return
        end

        user = data['user'] || 'anonymous'
        room.add_user(user, ws)

        send_message(ws, { type: 'joined', room: room_name, user: user })
        broadcast({ type: 'user_joined', room: room_name, user: user }, ws)

        logger.info "User '#{user}' joined room '#{room_name}'"

      when 'message'
        room_name = data['room']
        content = data['content']
        user = data['user'] || 'anonymous'

        unless room_name && content
          send_error(ws, 'room and content required')
          return
        end

        room = Room.find(room_name)
        unless room
          send_error(ws, "Room '#{room_name}' not found")
          return
        end

        chat_message = {
          type: 'chat',
          room: room_name,
          user: user,
          content: content,
          timestamp: Time.now.iso8601
        }

        room.broadcast(chat_message, ws)
        logger.info "Message in '#{room_name}' from '#{user}': #{content}"

      when 'leave'
        room_name = data['room']
        user = data['user'] || 'anonymous'

        room = Room.find(room_name)
        room&.remove_user(user, ws) if room

        broadcast({ type: 'user_left', room: room_name, user: user })
        send_message(ws, { type: 'left', room: room_name })

        logger.info "User '#{user}' left room '#{room_name}'"
      else
        send_error(ws, "Unknown message type: #{type}")
      end
    end

    def send_message(ws, data)
      return unless ws && ws.readyState == Faye::WebSocket::API::Constants::READY_STATE_OPEN
      ws.send(JSON.generate(data))
    rescue StandardError => e
      # Connection likely closed
    end

    def send_error(ws, message)
      send_message(ws, { type: 'error', message: message })
    end
  end
end
