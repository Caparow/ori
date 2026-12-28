import {type BaboonGeneratedLatest} from '../../BaboonSharedRuntime'
import {BaboonBinReader, BaboonBinWriter, BaboonCodecContext, BaboonDecoderFailure, BaboonEncoderFailure, BinTools, Lazy} from '../../BaboonSharedRuntime'

export class LinkPeer implements BaboonGeneratedLatest {
    private readonly _id: string;
    private readonly _title: string;
    private readonly _type: string;
    private readonly _status: string;
    private readonly _disposition: string | undefined;
    private readonly _resolution: string | undefined;
    private readonly _archived: boolean;
    private readonly _ancestorHistorical: boolean;

    constructor(id: string, title: string, type_: string, status: string, disposition: string | undefined, resolution: string | undefined, archived: boolean, ancestorHistorical: boolean) {
        this._id = id
        this._title = title
        this._type = type_
        this._status = status
        this._disposition = disposition
        this._resolution = resolution
        this._archived = archived
        this._ancestorHistorical = ancestorHistorical
    }

    public get id(): string {
        return this._id;
    }
    public get title(): string {
        return this._title;
    }
    public get type_(): string {
        return this._type;
    }
    public get status(): string {
        return this._status;
    }
    public get disposition(): string | undefined {
        return this._disposition;
    }
    public get resolution(): string | undefined {
        return this._resolution;
    }
    public get archived(): boolean {
        return this._archived;
    }
    public get ancestorHistorical(): boolean {
        return this._ancestorHistorical;
    }

    public toJSON(): Record<string, unknown> {
        return {
            id: this._id,
            title: this._title,
            type: this._type,
            status: this._status,
            disposition: this._disposition !== undefined ? this._disposition : undefined,
            resolution: this._resolution !== undefined ? this._resolution : undefined,
            archived: this._archived,
            ancestorHistorical: this._ancestorHistorical
        };
    }

    public with(overrides: {id?: string; title?: string; type?: string; status?: string; disposition?: string | undefined; resolution?: string | undefined; archived?: boolean; ancestorHistorical?: boolean}): LinkPeer {
        return new LinkPeer(
            'id' in overrides ? overrides.id! : this._id,
            'title' in overrides ? overrides.title! : this._title,
            'type' in overrides ? overrides.type! : this._type,
            'status' in overrides ? overrides.status! : this._status,
            'disposition' in overrides ? overrides.disposition! : this._disposition,
            'resolution' in overrides ? overrides.resolution! : this._resolution,
            'archived' in overrides ? overrides.archived! : this._archived,
            'ancestorHistorical' in overrides ? overrides.ancestorHistorical! : this._ancestorHistorical
        );
    }

    public static fromPlain(obj: {id: string; title: string; type: string; status: string; disposition: string | undefined; resolution: string | undefined; archived: boolean; ancestorHistorical: boolean}): LinkPeer {
        return new LinkPeer(
            obj.id,
            obj.title,
            obj.type,
            obj.status,
            obj.disposition,
            obj.resolution,
            obj.archived,
            obj.ancestorHistorical
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return LinkPeer.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return LinkPeer.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#LinkPeer'
    public baboonTypeIdentifier() {
        return LinkPeer.BaboonTypeIdentifier
    }
    public static readonly BaboonSameInVersions = ["1.0.0"]
    public baboonSameInVersions() {
        return LinkPeer.BaboonSameInVersions
    }
    public static readonly BaboonForwardReadable: { readonly [version: string]: string } = { "1.0.0": "identical" }
    public baboonForwardReadable() {
        return LinkPeer.BaboonForwardReadable
    }
    public static readonly BaboonMinReaderVersions: { readonly [tier: string]: string } = { "json-additive": "1.0.0", "prefix-compact": "1.0.0", "prefix-any-mode": "1.0.0", "identical": "1.0.0" }
    public baboonMinReaderVersions() {
        return LinkPeer.BaboonMinReaderVersions
    }
    public static jsonCodec(): LinkPeer_JsonCodec {
        return LinkPeer_JsonCodec.instance
    }
    public static binCodec(): LinkPeer_UEBACodec {
        return LinkPeer_UEBACodec.instance
    }
}

export class LinkPeer_JsonCodec {
    public encode(ctx: BaboonCodecContext, value: LinkPeer): unknown {
        if (this !== LinkPeer_JsonCodec.lazyInstance.value) {
          return LinkPeer_JsonCodec.lazyInstance.value.encode(ctx, value)
        }
    
        return {
            "id": value.id,
            "title": value.title,
            "type": value.type_,
            "status": value.status,
            "disposition": value.disposition === undefined ? null : value.disposition,
            "resolution": value.resolution === undefined ? null : value.resolution,
            "archived": value.archived,
            "ancestorHistorical": value.ancestorHistorical,
        }
    }
    public decode(ctx: BaboonCodecContext, json: unknown): LinkPeer {
        if (this !== LinkPeer_JsonCodec .lazyInstance.value) {
            return LinkPeer_JsonCodec.lazyInstance.value.decode(ctx, json)
        }
    
        const obj = json as Record<string, unknown>;
        return new LinkPeer (
            obj["id"] as string,
            obj["title"] as string,
            obj["type"] as string,
            obj["status"] as string,
            obj["disposition"] === undefined || obj["disposition"] === null ? undefined : obj["disposition"] === undefined || obj["disposition"] === null ? undefined : obj["disposition"] as string,
            obj["resolution"] === undefined || obj["resolution"] === null ? undefined : obj["resolution"] === undefined || obj["resolution"] === null ? undefined : obj["resolution"] as string,
            obj["archived"] as boolean,
            obj["ancestorHistorical"] as boolean,
        )
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return LinkPeer_JsonCodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return LinkPeer_JsonCodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#LinkPeer'
    public baboonTypeIdentifier() {
        return LinkPeer_JsonCodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new LinkPeer_JsonCodec())
    public static get instance(): LinkPeer_JsonCodec {
        return LinkPeer_JsonCodec.lazyInstance.value
    }
}

export class LinkPeer_UEBACodec {
    public encode(ctx: BaboonCodecContext, value: LinkPeer, writer: BaboonBinWriter): void {
        if (this !== LinkPeer_UEBACodec.lazyInstance.value) {
            LinkPeer_UEBACodec.lazyInstance.value.encode(ctx, value, writer); return;
        }
    
        if (ctx.useIndices) {
            BinTools.writeByte(writer, 0x01);
            const buffer = new BaboonBinWriter();
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeString(buffer, value.id);
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeString(buffer, value.title);
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeString(buffer, value.type_);
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeString(buffer, value.status);
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.disposition === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.disposition);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.resolution === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.resolution);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                
                BinTools.writeBool(buffer, value.archived);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            {
                const before = buffer.position();
                
                BinTools.writeBool(buffer, value.ancestorHistorical);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            writer.writeAll(buffer.toBytes());
        } else {
            BinTools.writeByte(writer, 0x00)
            BinTools.writeString(writer, value.id);
            BinTools.writeString(writer, value.title);
            BinTools.writeString(writer, value.type_);
            BinTools.writeString(writer, value.status);
            if (value.disposition === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.disposition);
            }
            if (value.resolution === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.resolution);
            }
            BinTools.writeBool(writer, value.archived);
            BinTools.writeBool(writer, value.ancestorHistorical);
        }
    }
    
    public decode(ctx: BaboonCodecContext, reader: BaboonBinReader): LinkPeer {
        if (this !== LinkPeer_UEBACodec .lazyInstance.value) {
            return LinkPeer_UEBACodec.lazyInstance.value.decode(ctx, reader)
        }
    
        const indexCount = BinTools.consumeIndex(reader, 6);
        if (ctx.useIndices && indexCount !== 6) throw new BaboonDecoderFailure("Unexpected UEBA index count: " + indexCount);
        const id = BinTools.readString(reader);
        const title = BinTools.readString(reader);
        const type_ = BinTools.readString(reader);
        const status = BinTools.readString(reader);
        const disposition = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const resolution = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const archived = BinTools.readBool(reader);
        const ancestorHistorical = BinTools.readBool(reader);
        return new LinkPeer(
            id,
            title,
            type_,
            status,
            disposition,
            resolution,
            archived,
            ancestorHistorical,
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return LinkPeer_UEBACodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return LinkPeer_UEBACodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#LinkPeer'
    public baboonTypeIdentifier() {
        return LinkPeer_UEBACodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new LinkPeer_UEBACodec())
    public static get instance(): LinkPeer_UEBACodec {
        return LinkPeer_UEBACodec.lazyInstance.value
    }
}